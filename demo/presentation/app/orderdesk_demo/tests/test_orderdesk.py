"""Operator-run tests. Authoring these tests is not a runtime verification receipt."""
import io
import json
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

from orderdesk.api import OrderController, router
from orderdesk.http import Request, make_handler
from orderdesk.inventory import Inventory
from orderdesk.models import OrderError
from orderdesk.repository import SQLiteOrderRepository
from orderdesk.service import OrderService


class OrderDeskTests(unittest.TestCase):
    def setUp(self):
        self.repository = SQLiteOrderRepository(":memory:")
        self.addCleanup(self.repository.close)
        self.inventory = Inventory()
        self.service = OrderService(self.repository, self.inventory)
        self.controller = OrderController(self.service)

    def payload(self, **changes):
        return {"items": [{"sku": "notebook", "quantity": 2}],
                "payment_token": "approve", "idempotency_key": "demo001", **changes}

    def test_success_and_replay(self):
        order, created = self.service.place_order(self.payload())
        self.assertTrue(created)
        self.assertEqual(order.total_cents, 1300)
        self.assertEqual(self.service.get_order(order.order_id), order)
        self.assertEqual(self.service.place_order(self.payload()), (order, False))
        self.assertEqual(self.inventory.stock["notebook"], 10)
        self.assertEqual(len(self.service.gateway.charges), 1)

    def test_changed_request_conflicts(self):
        self.service.place_order(self.payload())
        with self.assertRaises(OrderError) as caught:
            self.service.place_order(self.payload(payment_token="decline"))
        self.assertEqual(caught.exception.status, 409)
        self.assertEqual(self.inventory.stock["notebook"], 10)

    def test_invalid_requests_have_no_effects(self):
        for changes in ({"items": []}, {"items": [{"sku": "mug", "quantity": True}]},
                        {"items": [{"sku": "mug", "quantity": 1.5}]},
                        {"items": [{"sku": "mug", "quantity": 21}]},
                        {"items": [{"sku": "missing", "quantity": 1}]},
                        {"idempotency_key": ""}, {"payment_token": "real"}):
            with self.subTest(changes=changes), self.assertRaises(OrderError):
                self.service.place_order(self.payload(**changes))
        self.assertEqual(self.inventory.stock["notebook"], 12)
        self.assertFalse(self.service.gateway.charges)

    def test_reservation_is_all_or_nothing(self):
        items = [{"sku": "mug", "quantity": 1}, {"sku": "notebook", "quantity": 13}]
        with self.assertRaises(OrderError) as caught:
            self.service.place_order(self.payload(items=items))
        self.assertEqual(caught.exception.status, 409)
        self.assertEqual(self.inventory.stock["notebook"], 12)
        self.assertEqual(self.inventory.stock["mug"], 5)

    def test_decline_releases_stock_and_does_not_consume_key(self):
        with self.assertRaises(OrderError) as caught:
            self.service.place_order(self.payload(payment_token="decline"))
        self.assertEqual(caught.exception.status, 402)
        self.assertEqual(self.inventory.stock["notebook"], 12)
        self.assertIsNone(self.repository.find_by_key("demo001"))
        self.assertFalse(self.service.gateway.charges)
        self.assertTrue(self.service.place_order(self.payload())[1])

    def test_save_failure_refunds_and_releases(self):
        with patch.object(self.repository, "save", side_effect=OSError("synthetic failure")):
            with self.assertRaises(OSError):
                self.service.place_order(self.payload())
        self.assertFalse(self.service.gateway.charges)
        self.assertEqual(self.inventory.stock["notebook"], 12)
        self.assertIsNone(self.repository.find_by_key("demo001"))

    def test_persistence_across_repository_reopen(self):
        with tempfile.TemporaryDirectory(prefix="orderdesk-") as directory:
            path = str(Path(directory) / "orders.sqlite3")
            first = SQLiteOrderRepository(path)
            try:
                order, _ = OrderService(first, Inventory()).place_order(self.payload())
            finally:
                first.close()
            second = SQLiteOrderRepository(path)
            try:
                restarted = OrderService(second, Inventory())
                self.assertEqual(restarted.place_order(self.payload()), (order, False))
                self.assertEqual(restarted.inventory.stock["notebook"], 12)
                self.assertFalse(restarted.gateway.charges)
            finally:
                second.close()

    def test_registered_routes_bind_controller(self):
        self.assertEqual(router.dispatch(self.controller, "GET", "/health", Request()).status, 200)
        self.assertEqual(router.dispatch(self.controller, "GET", "/catalog", Request()).status, 200)
        created = router.dispatch(self.controller, "POST", "/orders", Request(self.payload()))
        self.assertEqual(created.status, 201)
        fetched = router.dispatch(self.controller, "GET", created.headers["Location"], Request())
        self.assertEqual(fetched.body["order"], created.body["order"])
        denied = router.dispatch(self.controller, "DELETE", "/orders", Request())
        self.assertEqual((denied.status, denied.headers["Allow"]), (405, "POST"))
        self.assertEqual(router.dispatch(self.controller, "GET", "/absent", Request()).status, 404)

    def exchange(self, method, target, body=b"", headers="", host="localhost:8765", port=8765):
        handler_class = make_handler(router, self.controller)
        handler = handler_class.__new__(handler_class)
        host_header = f"Host: {host}\r\n" if host is not None else ""
        handler.rfile = io.BytesIO((f"{method} {target} HTTP/1.0\r\n"
                                  f"{host_header}{headers}\r\n").encode() + body)
        handler.wfile = io.BytesIO()
        handler.server = SimpleNamespace(server_address=("127.0.0.1", port))
        handler.client_address = ("127.0.0.1", 1)
        handler.log_message = lambda *args: None
        handler.handle_one_request()
        head, payload = handler.wfile.getvalue().split(b"\r\n\r\n", 1)
        return int(head.split()[1]), json.loads(payload)

    def test_http_json_and_query(self):
        body = json.dumps(self.payload()).encode()
        status, payload = self.exchange("POST", "/orders?source=demo", body,
                                       f"Content-Type: application/json\r\nContent-Length: {len(body)}\r\n")
        self.assertEqual(status, 201)
        self.assertEqual(payload["order"]["total_cents"], 1300)
        self.assertEqual(self.exchange("GET", "/health?probe=yes")[0], 200)
        self.assertEqual(self.exchange("GET", "/orders/missing")[0], 404)

    def test_http_rejections(self):
        cases = [("POST", "/orders", b"", "", 415),
                 ("POST", "/orders", b"{", "Content-Type: application/json\r\nContent-Length: 1\r\n", 400),
                 ("POST", "/orders", b"", "Content-Length: 65537\r\n", 413),
                 ("POST", "/orders", b"", "Transfer-Encoding: chunked\r\n", 400),
                 ("GET", "/health", b"", "Content-Length: -1\r\n", 400),
                 ("PUT", "/orders", b"", "", 405),
                 ("BREW", "/orders", b"", "", 405),
                 ("GET", "/missing", b"", "", 404)]
        for method, target, body, headers, expected in cases:
            with self.subTest(method=method, target=target, headers=headers):
                self.assertEqual(self.exchange(method, target, body, headers)[0], expected)

    def test_http_local_authorities_and_origins(self):
        for host in ("localhost:9123", "127.0.0.1:9123", "LOCALHOST:9123"):
            for origin in ("", "Origin: http://localhost:9123\r\n",
                           "Origin: http://127.0.0.1:9123\r\n"):
                with self.subTest(host=host, origin=origin):
                    self.assertEqual(self.exchange("GET", "/health", headers=origin,
                                                   host=host, port=9123)[0], 200)
        self.assertEqual(self.exchange("GET", "/health", host="localhost", port=80)[0], 200)

    def test_http_authority_guard_precedes_body_and_dispatch(self):
        cases = [(None, ""), ("foreign.example:8765", ""), ("localhost", ""),
                 ("localhost:9123", ""), ("localhost:8765", "Host: localhost:8765\r\n"),
                 ("localhost:8765@foreign.example", ""), ("localhost:8765", "Origin: null\r\n"),
                 ("localhost:8765", "Origin: http://foreign.example:8765\r\n"),
                 ("localhost:8765", "Origin: http://localhost:9123\r\n"),
                 ("localhost:8765", "Origin: https://localhost:8765\r\n"),
                 ("localhost:8765", "Origin: http://localhost:8765/\r\n"),
                 ("localhost:8765", "Origin: http://localhost:8765\r\nOrigin: null\r\n")]
        with patch.object(router, "dispatch") as dispatch:
            for host, headers in cases:
                with self.subTest(host=host, headers=headers):
                    status, body = self.exchange("POST", "/orders", b"{", headers +
                        "Content-Type: application/json\r\nContent-Length: 1\r\n", host=host)
                    self.assertEqual(status, 403)
                    self.assertIn(body, ({"error": "Request authority not allowed"},
                                         {"error": "Request origin not allowed"}))
            dispatch.assert_not_called()
        self.assertFalse(self.service.gateway.charges)
        self.assertEqual(self.inventory.stock["notebook"], 12)


if __name__ == "__main__":
    unittest.main()
