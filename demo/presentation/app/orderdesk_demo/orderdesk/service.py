import hashlib
import json
from uuid import uuid4

from orderdesk.inventory import Inventory
from orderdesk.models import Order, OrderError, validate_request
from orderdesk.payments import SandboxPaymentGateway
from orderdesk.repository import SQLiteOrderRepository


class OrderService:
    def __init__(self, repository: SQLiteOrderRepository, inventory: Inventory):
        self.repository = repository
        self.inventory = inventory
        self.gateway = SandboxPaymentGateway()

    def place_order(self, data: object) -> tuple[Order, bool]:
        items, token, key = validate_request(data)
        fingerprint = hashlib.sha256(json.dumps([items, token]).encode()).hexdigest()
        existing = self.repository.find_by_key(key)
        if existing:
            if existing[0] != fingerprint:
                raise OrderError("Idempotency key already used for another request", 409)
            return existing[1], False
        # A future fraud policy belongs here, before any reservation or charge.
        lines = self.inventory.reserve(items)
        payment_id = None
        try:
            total = sum(line.quantity * line.unit_price_cents for line in lines)
            payment_id = self.gateway.charge(total, token)
            order = Order(uuid4().hex, lines, total, payment_id)
            self.repository.save(order, key, fingerprint)
        except Exception:
            try:
                if payment_id is not None:
                    self.gateway.refund(payment_id)
            finally:
                self.inventory.release(lines)
            raise
        return order, True

    def get_order(self, order_id: str) -> Order:
        order = self.repository.get(order_id)
        if order is None:
            raise OrderError("Order not found", 404)
        return order
