from uuid import uuid4

from orderdesk.models import OrderError


class PaymentGateway:
    def charge(self, total_cents: int, token: str) -> str:
        raise NotImplementedError

    def refund(self, payment_id: str) -> None:
        raise NotImplementedError


class SandboxPaymentGateway(PaymentGateway):
    """No external calls or real funds; state lasts for this process only."""

    def __init__(self):
        self.charges: dict[str, int] = {}

    def charge(self, total_cents: int, token: str) -> str:
        if token == "decline":
            raise OrderError("Sandbox payment declined", 402)
        if token != "approve" or type(total_cents) is not int or total_cents <= 0:
            raise OrderError("Invalid sandbox charge")
        payment_id = "sandbox_" + uuid4().hex
        self.charges[payment_id] = total_cents
        return payment_id

    def refund(self, payment_id: str) -> None:
        self.charges.pop(payment_id, None)
