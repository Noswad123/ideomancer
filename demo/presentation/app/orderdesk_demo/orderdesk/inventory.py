from orderdesk.models import OrderError, OrderLine


class Inventory:
    def __init__(self):
        self.prices = {"notebook": 650, "pencil": 125, "mug": 1400}
        self.stock = {"notebook": 12, "pencil": 40, "mug": 5}

    def catalog(self) -> list[dict]:
        return [{"sku": sku, "unit_price_cents": price, "available": self.stock[sku]}
                for sku, price in self.prices.items()]

    def reserve(self, items: list[tuple[str, int]]) -> list[OrderLine]:
        for sku, quantity in items:
            if sku not in self.prices:
                raise OrderError("Unknown sku: " + sku)
            if self.stock[sku] < quantity:
                raise OrderError("Insufficient stock: " + sku, 409)
        lines = [OrderLine(sku, quantity, self.prices[sku]) for sku, quantity in items]
        for line in lines:
            self.stock[line.sku] -= line.quantity
        return lines

    def release(self, lines: list[OrderLine]) -> None:
        for line in lines:
            self.stock[line.sku] += line.quantity
