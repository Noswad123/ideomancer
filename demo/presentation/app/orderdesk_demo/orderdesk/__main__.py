import argparse
from http.server import HTTPServer

from orderdesk.api import OrderController, router
from orderdesk.http import make_handler
from orderdesk.inventory import Inventory
from orderdesk.repository import SQLiteOrderRepository
from orderdesk.service import OrderService


def main() -> None:
    parser = argparse.ArgumentParser(description="Loopback-only synthetic OrderDesk")
    parser.add_argument("--port", type=int, default=8765)
    parser.add_argument("--database", default="./orders.sqlite3")
    args = parser.parse_args()
    if not 1 <= args.port <= 65535:
        parser.error("port must be 1..65535")
    repository = SQLiteOrderRepository(args.database)
    try:
        service = OrderService(repository, Inventory())
        controller = OrderController(service)
        with HTTPServer(("127.0.0.1", args.port), make_handler(router, controller)) as server:
            print(f"Synthetic OrderDesk at http://127.0.0.1:{args.port}; Ctrl-C to stop", flush=True)
            try:
                server.serve_forever()
            except KeyboardInterrupt:
                pass
    finally:
        repository.close()


if __name__ == "__main__":
    main()
