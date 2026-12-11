# Synthetic OrderDesk

An independently authored, standard-library-only Python 3.12 demo of a small
order workflow. All catalog entries, prices, tokens and identifiers are synthetic.
No dependencies, installation step, secrets, real payments or outbound network
calls. The HTTP listener binds only to `127.0.0.1`.

**Verification boundary:** this app and its tests were authored and statically
reviewed only. They have not been executed or imported by the authoring agent.
The following commands are for a human operator, not an analysis/build step.

## Run Manually

From this directory (`demo/presentation/app/orderdesk_demo`):

```sh
python3.12 -B -m orderdesk --port 8765 --database ./orders.sqlite3
```

Stop with Ctrl-C. The database is created automatically; its parent directory must
exist and be writable. Choose a new database filename for an independent session.
SQLite files are ignored by Git. There is no migration tool or package install.

In another terminal, inspect health and the current catalog:

```sh
curl -i http://127.0.0.1:8765/health
curl -i 'http://127.0.0.1:8765/catalog?source=presentation'
```

Create an order for two notebooks (1300 USD cents, HTTP 201):

```sh
curl -i http://127.0.0.1:8765/orders -H 'Content-Type: application/json' \
  -d '{"items":[{"sku":"notebook","quantity":2}],"payment_token":"approve","idempotency_key":"demo001"}'
```

Repeat the exact command for HTTP 200, `replayed: true`, and the same order ID,
without another reservation or charge. The response's `Location` header is the
path for `GET /orders/{order_id}`. Change the quantity with the same key to see 409.

Independent failure scenarios (no order saved):

```sh
# Validation failure: HTTP 400, booleans are not quantities.
curl -i http://127.0.0.1:8765/orders -H 'Content-Type: application/json' \
  -d '{"items":[{"sku":"pencil","quantity":true}],"payment_token":"approve","idempotency_key":"invalid001"}'
# Stock shortage: HTTP 409, initial mug stock is five.
curl -i http://127.0.0.1:8765/orders -H 'Content-Type: application/json' \
  -d '{"items":[{"sku":"mug","quantity":6}],"payment_token":"approve","idempotency_key":"short001"}'
# Deterministic sandbox decline: HTTP 402, reservation released.
curl -i http://127.0.0.1:8765/orders -H 'Content-Type: application/json' \
  -d '{"items":[{"sku":"pencil","quantity":1}],"payment_token":"decline","idempotency_key":"decline001"}'
```

## Design And API

`http.py` owns JSON framing, the 64 KiB body cap, query parsing and a genuine small
`Router`. `api.py` registers controller methods with `@router.get` / `@router.post`;
dispatch binds the registered method name to the controller instance. These are
synthetic application registrations, not FastAPI or a claim of framework semantics.

| Method | Path | Result |
| --- | --- | --- |
| GET | `/health` | 200 synthetic sandbox status |
| GET | `/catalog` | 200 SKU, integer price cents, available stock, USD |
| POST | `/orders` | 201 created; 200 idempotent replay |
| GET | `/orders/{order_id}` | 200 saved order or 404 |

Application errors have `{"error":"message"}` bodies. Unknown paths yield 404;
unsupported HTTP methods on known paths yield 405 with `Allow`. Malformed JSON yields
400, non-JSON POST content type 415, oversized bodies 413, unexpected failures 500
without exception details in responses. Chunked bodies are deliberately rejected.
Queries are parsed (at most 50 fields), but these endpoints do not interpret them.
Malformed HTTP request lines/headers may receive the standard library's own error
response before reaching the JSON adapter.

Before reading a body or dispatching, the adapter requires exactly one `Host`
matching `127.0.0.1:<bound-port>` or `localhost:<bound-port>` (bare names only when
the actual server port is 80). An optional `Origin` must occur once and exactly
match an HTTP origin using either allowed authority, case-insensitively. Foreign,
`null`, multiple, wrong-port and HTTPS origins are rejected with generic 403 JSON
errors, without echoing header values. Originless CLI requests remain allowed.

`orderdesk.api.OrderController` calls `orderdesk.service.OrderService`.
The service validates, checks a normalized request fingerprint, reserves stock,
charges the sandbox, and saves the order and unique idempotency key together in
SQLite. Declines release stock; save failures attempt refund and release. Only
successful orders consume keys. Item order is normalized; quantities are 1..20,
with 1..10 distinct SKUs. Prices are server-owned integer cents, never floats.

Typed constructor parameters store `SQLiteOrderRepository` and `Inventory`.
`self.gateway = SandboxPaymentGateway()` is an explicit constructor-call assignment;
`SandboxPaymentGateway(PaymentGateway)` supplies an inheritance example. Dataclass
fields include primitives, `list[OrderLine]`, and `str | None`. Static candidates
are not proof of runtime dispatch, especially for controller binding by `getattr`
or any future runtime-injected replacement. For presentation extraction, select
only the nine `orderdesk/*.py` files, not tests, databases or README examples.

## Limits And Extension

This is unauthenticated, nonproduction `http.server` software. Do not expose it
through a proxy/tunnel or send personal data. The single-threaded server serializes
requests; service/inventory/gateway and the SQLite connection are not a concurrent
worker design. Use only one process per database. Slow clients can stall the demo
until the five-second socket timeout; there is no availability guarantee.
Host/Origin allowlists mitigate browser DNS rebinding and foreign-origin requests;
they are not authentication and do not stop local clients that forge headers.
No Fetch Metadata policy is implemented. Do not treat these checks as permission
to expose the service beyond loopback or place it behind a proxy.

Orders and idempotency fingerprints persist. Inventory and sandbox charge records
do not: restarting resets stock and forgets charges, while saved orders still replay
without charging. A crash between reservation, charge and commit is not recovered.
Compensation is best effort, not a distributed transaction or exactly-once guarantee.
SQLite schema evolution, refund reconciliation, durable inventory and multiworker
idempotency coordination are intentionally out of scope. Sandbox decisions are
deterministic by token, but generated order/payment IDs are random.

A future fraud policy can be called at the marked service boundary after replay
detection and before reservation. Keep HTTP concerns in the adapter; define policy
failure behavior and tests before introducing side effects or external integrations.

## Operator-Only Tests

The suite covers success, replay/conflict, validation, atomic reservation, decline,
save-failure compensation, persistence/restart limitations, routes and in-memory
HTTP request handling, including Host/Origin rejection before body validation and
dispatch. It does not bind a socket or prove live-server behavior.
Use a verified disk-backed cache directory for the one temporary SQLite fixture;
the fixture and shell trap remove only their own artifacts. From this directory:

```sh
(
  cache="${XDG_CACHE_HOME:-$HOME/.cache}/agent-test-runs"
  mkdir -p "$cache"
  df -h "$cache"  # Confirm disk-backed storage and sufficient space before continuing.
  run=$(mktemp -d "$cache/orderdesk.XXXXXX") || exit 1
  trap 'rm -rf "$run"' EXIT
  trap 'exit 130' INT
  trap 'exit 143' TERM
  TMPDIR="$run" python3.12 -B -m unittest discover -s tests -v
)
```

No test, import, server startup, build, installation or runtime check was performed
during authoring. Native source extraction by the presentation owner is separate
from runtime verification. No build/cache artifacts were created by authoring.
