from dataclasses import dataclass, field
from http.server import BaseHTTPRequestHandler
import json
import logging
import re
from urllib.parse import parse_qs, urlsplit

from orderdesk.models import OrderError


@dataclass
class Request:
    body: object = None
    query: dict[str, list[str]] = field(default_factory=dict)


@dataclass
class Response:
    status: int
    body: object
    headers: dict[str, str] = field(default_factory=dict)


class Router:
    """Local registration, not a third-party framework or framework emulation."""

    def __init__(self):
        self.routes = []

    def register(self, method: str, path: str):
        pattern = re.compile("^" + re.escape(path).replace(
            re.escape("{order_id}"), r"(?P<order_id>[A-Za-z0-9_-]+)") + "$")

        def decorate(function):
            self.routes.append((method, pattern, function.__name__))
            return function
        return decorate

    def get(self, path: str):
        return self.register("GET", path)

    def post(self, path: str):
        return self.register("POST", path)

    def dispatch(self, controller: object, method: str, path: str, request: Request) -> Response:
        allowed = []
        for verb, pattern, name in self.routes:
            match = pattern.fullmatch(path)
            if match:
                allowed.append(verb)
                if method == verb:
                    return getattr(controller, name)(request, **match.groupdict())
        if allowed:
            return Response(405, {"error": "Method not allowed"}, {"Allow": ", ".join(allowed)})
        return Response(404, {"error": "Route not found"})


def make_handler(router: Router, controller: object) -> type[BaseHTTPRequestHandler]:
    class Handler(BaseHTTPRequestHandler):
        def handle_request(self):
            self.close_connection = True
            try:
                port = self.server.server_address[1]
                authorities = {f"127.0.0.1:{port}", f"localhost:{port}"}
                if port == 80:
                    authorities.update({"127.0.0.1", "localhost"})
                hosts = self.headers.get_all("Host", [])
                origins = self.headers.get_all("Origin", [])
                # Exact allowlists reject rebinding domains and ambiguous headers.
                if len(hosts) != 1 or hosts[0].lower() not in authorities:
                    raise OrderError("Request authority not allowed", 403)
                if origins and (len(origins) != 1 or origins[0].lower() not in
                                {"http://" + authority for authority in authorities}):
                    raise OrderError("Request origin not allowed", 403)
                target = urlsplit(self.path)
                request = Request(query=parse_qs(target.query, max_num_fields=50))
                if self.headers.get("Transfer-Encoding"):
                    raise OrderError("Transfer-Encoding is not supported")
                lengths = self.headers.get_all("Content-Length", [])
                if len(lengths) > 1:
                    raise OrderError("Multiple Content-Length headers")
                text = lengths[0] if lengths else "0"
                if not text.isascii() or not text.isdecimal():
                    raise OrderError("Invalid Content-Length")
                length = int(text)
                if length > 65536:
                    raise OrderError("Body exceeds 64 KiB", 413)
                if self.command == "POST":
                    if self.headers.get_content_type() != "application/json":
                        raise OrderError("Expected application/json", 415)
                    raw = self.rfile.read(length)
                    if len(raw) != length:
                        raise OrderError("Incomplete request body")
                    try:
                        request.body = json.loads(raw.decode("utf-8"), parse_constant=self.bad_constant)
                    except (ValueError, UnicodeError, RecursionError):
                        raise OrderError("Invalid UTF-8 JSON") from None
                response = router.dispatch(controller, self.command, target.path, request)
            except OrderError as error:
                response = Response(error.status, {"error": str(error)})
            except ValueError:
                response = Response(400, {"error": "Invalid request target or length"})
            except Exception:
                logging.exception("Request failed")
                response = Response(500, {"error": "Internal demo error"})
            payload = json.dumps(response.body).encode("utf-8")
            self.send_response(response.status)
            self.send_header("Content-Type", "application/json; charset=utf-8")
            self.send_header("Content-Length", str(len(payload)))
            self.send_header("Connection", "close")
            for key, value in response.headers.items():
                self.send_header(key, value)
            self.end_headers()
            if self.command != "HEAD":
                self.wfile.write(payload)

        @staticmethod
        def bad_constant(value):
            raise ValueError("Non-finite JSON number")

        def setup(self):
            super().setup()
            self.connection.settimeout(5)

        def __getattr__(self, name):
            # Let the router return 405/404 even for otherwise unknown HTTP verbs.
            if name.startswith("do_"):
                return self.handle_request
            raise AttributeError(name)

        do_GET = handle_request
        do_POST = handle_request
        do_PUT = handle_request
        do_PATCH = handle_request
        do_DELETE = handle_request
        do_HEAD = handle_request
        do_OPTIONS = handle_request

    return Handler
