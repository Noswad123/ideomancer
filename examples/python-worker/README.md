# Source-only Python worker

## Overview

Current workflow: **extract → optional interpret → explore**. This ordinary Python
module has no HTTP endpoint, web framework, OpenAPI file, third-party package or
network client. It demonstrates static callable candidates, not automatic discovery
of a complete business workflow. Ideomancer never imports or executes this module.

## API / Interfaces

Use an existing current `ideomancer` binary from the repository root. `extract`
defaults to the trusted Python >=3.12 helper; `--python-backend native` explicitly
opts into experimental embedded Ruff without a Python executable or helper fallback.
Output defaults to `.ideomancer/extractions` and includes saved catalog/evidence,
baseline `views/view-model/model.json`, and separate receipts/legacy structural data.

## Data Flow

Extract once, list candidates from saved data, then explicitly select `run_batch`
with `--view services|network`. Both views are purely static: no agent, interpreter,
live rescan or application code. Services can follow supported class/method targets;
unresolved builtin/string operations remain boundaries. No network candidates is
a scoped static result, not an absence proof. The browser viewer uses the producer's
labels/groups/tree/links, not runtime inference.

## Edge Cases

- `--no-render` writes Mermaid/legend/offline HTML without Mermaid CLI. Omit it
  only with an independently trusted `mmdc` and its browser toolchain available.
- Workflow selection without `--view` is rejected, not sent to an agent or rescanned.
  `--context-hops 0..5` and `--context-facts 1..2000` bound local proof only.
- Callable views do not inspect conventional OpenAPI files; explicit `--openapi`
  requires an API entry. Keep generated artifacts private/ignored.
- Optional `interpret SAVED_INPUT --out RUN` consumes frozen complete saved input
  and contacts a trusted configured agent explicitly. Its exact output parent must
  exist outside the input/source tree. It labels/describes existing entities/groups
  only, preserving draft uncertainties, IDs and graph membership.

## Example usage

```sh
ideomancer extract examples/python-worker
ideomancer explore .ideomancer/extractions/python-worker --list --kind workflow --query run_batch
ideomancer explore .ideomancer/extractions/python-worker --entry run_batch --view services --no-render
ideomancer explore .ideomancer/extractions/python-worker --entry run_batch --view network --no-render
ideomancer explore .ideomancer/extractions/python-worker
```

Use the actual reported saved directory if different. Static HTML views are linked
from `SAVEDDIR/views/index.html`; default `explore` instead opens the local Svelte
viewer using trusted Node and existing viewer dependencies, without building.

## Related files

- `worker.py`: public static fixture, never a required executable step.
- [Source views](../../docs/discovery.md), [explorer](../../docs/explorer.md),
  [Native Python](../../docs/python-native-backend.md),
  [interpretation](../../docs/agent-workflow.md), [CLI migration](../../docs/pipeline-contract.md#breaking-cli-migration).
