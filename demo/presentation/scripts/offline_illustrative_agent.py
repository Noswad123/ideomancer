#!/usr/bin/env python3
"""Trusted, deterministic presentation fixture. No AI, network or app imports.

Only the controller request is opened. Curated descriptions are editorial rules,
not conclusions obtained by executing or inspecting the target application.
"""

import argparse
import json
import os
from pathlib import Path
import stat
import sys


MODEL = "presentation-offline-fixture"
RULES = {
    "orderdesk.service.OrderService": (
        "Order orchestration",
        "Curated demo role: coordinates the order-placement steps. Static references do not prove transaction or runtime behavior.",
    ),
    "orderdesk.api.OrderController": (
        "Order request boundary",
        "Curated demo role: translates order requests into service calls. This is naming, not proof of deployed HTTP behavior.",
    ),
    "orderdesk.repository.SQLiteOrderRepository": (
        "Order persistence boundary",
        "Curated demo role: names the saved SQLite repository declaration. No database was opened or queried to produce this annotation.",
    ),
}


def unique(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate JSON key")
        result[key] = value
    return result


def response(request):
    if request.get("protocolVersion") != "agent-execution.v1":
        raise ValueError("unsupported request protocol")
    if request.get("model") != MODEL:
        raise ValueError("explicit offline fixture model required")
    if not isinstance(request.get("requestId"), str) or not request["requestId"]:
        raise ValueError("missing request identity")
    packet = request["input"]
    if packet.get("schemaVersion") != "ideomancer.interpretation-packet.v2":
        raise ValueError("expected actual v2 packet")
    if len(json.dumps(packet).encode()) > 1024 * 1024:
        raise ValueError("packet exceeds fixture bound")
    entities, groups = packet["entities"], packet["groups"]
    if len(entities) > 500 or len(groups) > 128 or len(packet["evidence"]) > 4096:
        raise ValueError("packet inventory exceeds fixture bound")
    ids = [item["entityId"] for item in entities]
    group_ids = [item["id"] for item in groups]
    if (ids != packet["deliveredEntityIds"] or len(set(ids)) != len(ids)
            or group_ids != packet["deliveredGroupIds"]
            or len(set(group_ids)) != len(group_ids)):
        raise ValueError("inconsistent delivered target identities")
    citations = {item["factId"] for item in packet["evidence"]}
    baseline = packet["baselineSha256"]
    if not isinstance(baseline, str) or len(baseline) != 64 or any(
            char not in "0123456789abcdef" for char in baseline):
        raise ValueError("invalid baseline identity")
    overrides = []
    seen_symbols = set()
    for entity in entities:
        rule = RULES.get(entity.get("symbol"))
        if rule is None or entity.get("kind") != "class":
            continue
        if entity["symbol"] in seen_symbols:
            raise ValueError("ambiguous curated declaration")
        seen_symbols.add(entity["symbol"])
        proof = sorted(set(entity["evidenceIds"]) & citations)
        if not proof:
            raise ValueError("curated target has no delivered citation")
        overrides.append({
            "entityId": entity["entityId"], "label": rule[0],
            "secondaryLabel": "Curated offline illustration; no AI provider",
            "description": rule[1], "evidenceIds": proof[:1],
            "rationale": "Editorial fixture rule matched this exact delivered declaration symbol; the citation grounds identity, not the business-role interpretation.",
        })
    manifest = {
        "schemaVersion": "ideomancer.interpretation.v1",
        "baselineSha256": baseline, "entityOverrides": overrides,
        "groupOverrides": [], "uncertainties": [
            "Deterministic curated fixture, not AI inference or runtime verification. Unannotated targets retain baseline naming.",
            "Static declarations and calls do not establish transaction safety, payment success, deployment or runtime ownership.",
        ],
    }
    return {"protocolVersion": "agent-execution.v1",
            "requestId": request["requestId"], "status": "completed",
            "model": MODEL, "output": manifest}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=["execute"])
    parser.add_argument("--request", type=Path, required=True)
    parser.add_argument("--json", action="store_true", required=True)
    args = parser.parse_args()
    try:
        if not args.request.is_absolute() or args.request.is_symlink():
            raise ValueError("expected regular absolute controller request")
        flags = os.O_RDONLY | os.O_NONBLOCK | os.O_NOFOLLOW
        with os.fdopen(os.open(args.request, flags), "rb") as stream:
            if not stat.S_ISREG(os.fstat(stream.fileno()).st_mode):
                raise ValueError("request must be a regular file")
            data = stream.read(2 * 1024 * 1024 + 1)
        if len(data) > 2 * 1024 * 1024:
            raise ValueError("request exceeds fixture bound")
        request = json.loads(data, object_pairs_hook=unique)
        output = response(request)
        sys.stdout.write(json.dumps(output, sort_keys=True, separators=(",", ":")) + "\n")
        return 0
    except (OSError, ValueError, KeyError, TypeError, RecursionError):
        # Do not echo packet contents, source/storage paths or private error bodies.
        sys.stderr.write("offline presentation fixture rejected its request\n")
        return 1


if __name__ == "__main__":
    sys.exit(main())
