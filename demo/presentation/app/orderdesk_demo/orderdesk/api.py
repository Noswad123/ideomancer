from orderdesk.http import Request, Response, Router
from orderdesk.service import OrderService


router = Router()


class OrderController:
    def __init__(self, service: OrderService):
        self.service = service

    # These decorators genuinely register methods consumed by Router.dispatch.
    @router.get("/health")
    def health(self, request: Request) -> Response:
        return Response(200, {"status": "ok", "mode": "synthetic-sandbox"})

    @router.get("/catalog")
    def catalog(self, request: Request) -> Response:
        return Response(200, {"items": self.service.inventory.catalog(), "currency": "USD"})

    @router.post("/orders")
    def create_order(self, request: Request) -> Response:
        order, created = self.service.place_order(request.body)
        return Response(201 if created else 200, {"order": order.to_dict(), "replayed": not created},
                        {"Location": "/orders/" + order.order_id})

    @router.get("/orders/{order_id}")
    def get_order(self, request: Request, order_id: str) -> Response:
        return Response(200, {"order": self.service.get_order(order_id).to_dict()})
