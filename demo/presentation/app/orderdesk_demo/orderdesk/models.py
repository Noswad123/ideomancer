from dataclasses import asdict, dataclass


class OrderError(Exception):
    def __init__(self, message: str, status: int = 400):
        super().__init__(message)
        self.status = status


@dataclass(frozen=True)
class OrderLine:
    sku: str
    quantity: int
    unit_price_cents: int


@dataclass(frozen=True)
class Order:
    order_id: str
    lines: list[OrderLine]
    total_cents: int
    payment_id: str | None
    status: str = "confirmed"

    def to_dict(self) -> dict:
        return asdict(self)

    @classmethod
    def from_dict(cls, data: dict) -> "Order":
        return cls(**{**data, "lines": [OrderLine(**line) for line in data["lines"]]})


def validate_request(data: object) -> tuple[list[tuple[str, int]], str, str]:
    if not isinstance(data, dict) or set(data) != {"items", "payment_token", "idempotency_key"}:
        raise OrderError("Expected items, payment_token and idempotency_key only")
    key = data["idempotency_key"]
    if not isinstance(key, str) or not 1 <= len(key) <= 80 or not key.isascii() or not key.isalnum():
        raise OrderError("idempotency_key must be 1..80 ASCII letters or digits")
    token = data["payment_token"]
    if token not in ("approve", "decline"):
        raise OrderError("Use sandbox payment_token approve or decline")
    items = data["items"]
    if not isinstance(items, list) or not 1 <= len(items) <= 10:
        raise OrderError("Expected 1..10 distinct items")
    lines = []
    for item in items:
        if not isinstance(item, dict) or set(item) != {"sku", "quantity"}:
            raise OrderError("Each item needs sku and quantity only")
        sku, quantity = item["sku"], item["quantity"]
        if not isinstance(sku, str) or not 1 <= len(sku) <= 40:
            raise OrderError("sku must be a string of 1..40 characters")
        if type(quantity) is not int or not 1 <= quantity <= 20:
            raise OrderError("quantity must be an integer from 1 to 20")
        if any(previous == sku for previous, _ in lines):
            raise OrderError("Duplicate sku")
        lines.append((sku, quantity))
    return sorted(lines), token, key
