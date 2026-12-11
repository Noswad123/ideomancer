import json
import sqlite3

from orderdesk.models import Order


class SQLiteOrderRepository:
    def __init__(self, database: str):
        self.connection = sqlite3.connect(database)
        with self.connection:
            self.connection.execute("""CREATE TABLE IF NOT EXISTS orders (
                order_id TEXT PRIMARY KEY, idempotency_key TEXT UNIQUE NOT NULL,
                fingerprint TEXT NOT NULL, payload TEXT NOT NULL)""")

    def find_by_key(self, key: str) -> tuple[str, Order] | None:
        row = self.connection.execute(
            "SELECT fingerprint, payload FROM orders WHERE idempotency_key = ?", (key,)
        ).fetchone()
        return (row[0], Order.from_dict(json.loads(row[1]))) if row else None

    def get(self, order_id: str) -> Order | None:
        row = self.connection.execute(
            "SELECT payload FROM orders WHERE order_id = ?", (order_id,)
        ).fetchone()
        return Order.from_dict(json.loads(row[0])) if row else None

    def save(self, order: Order, key: str, fingerprint: str) -> None:
        with self.connection:
            self.connection.execute("INSERT INTO orders VALUES (?, ?, ?, ?)",
                                    (order.order_id, key, fingerprint, json.dumps(order.to_dict())))

    def close(self) -> None:
        self.connection.close()
