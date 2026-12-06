# Renderer Component Derivation

This viewer contains a modified renderer-component fork of
[mermaid-js/mermaid-live-editor](https://github.com/mermaid-js/mermaid-live-editor),
not a fork of the complete editor application. The navigation, bundle reader,
call-observation projection and viewer shell are local Ideomancer code.

Immutable upstream commit: `a55881ce9261ee714bce1aeb47f2eb1d13e9ba6b`
(develop observed 2026-12-04; commit timestamp 2026-12-03T23:24:02Z).

Copyright (c) 2020 - 2023 Knut Sveidqvist. The full upstream MIT license is in
`LICENSE.upstream` and must accompany copies or substantial portions of the
derived renderer, including distributed builds. Dependency licenses are separate.

## Source Mapping

The identities below are Git blob SHA-1 hashes of the pristine upstream files,
not SHA-256 hashes of the modified local files.

| Upstream path | Destination | Pristine Git blob SHA-1 |
| --- | --- | --- |
| `src/lib/components/DiagramCanvas.svelte` | `src/upstream/DiagramCanvas.svelte` | `0870064169f58465860f890b24a747132869fc8a` |
| `src/lib/util/renderView.ts` | `src/upstream/renderView.ts` | `07c2bccf236e709d3975be0f289b5aadee6af4cb` |
| `src/lib/util/mermaid.ts` | `src/upstream/mermaid.ts` | `b2a5af4819b59a6aba0eed1c4d9089fc0decf624` |
| `LICENSE` | `LICENSE.upstream` | `cd39069e318f0aecadedc018389360f88ae23ad6` |

Retrieve pristine sources via
`https://raw.githubusercontent.com/mermaid-js/mermaid-live-editor/a55881ce9261ee714bce1aeb47f2eb1d13e9ba6b/<upstream-path>`.

## Reviewed Modifications

- Canvas retains the props-driven Svelte 5 effect, input cache, serialized promise
  queue and render-sequence invalidation. Removed fonts, lodash, rough rendering,
  editor configuration, editor callbacks and utility-class styling. Added fixed safe
  errors, teardown clearing and caller-owned request validity checks.
- Placement retains the render/placement result and SVG sizing flow. Replaced raw
  live `innerHTML` insertion with DOMPurify SVG sanitization, removed SVG styles,
  foreign objects, links, images, event handlers and external references. Removed
  `bindFunctions`, global DOM selectors and rough conversion. Added cross-instance
  serialization, owned staging, pre-placement generation checks and finally cleanup.
- Decimal Mermaid label escapes are restored once in sanitized SVG text nodes,
  never by reparsing HTML; route punctuation and signatures remain readable.
- Mermaid wrapper retains `initialize` then `render`. Removed example catalogs,
  extra layouts/diagram registrations, prefetching, parsing exports and theme
  management. Added the local grammar check and application-owned strict config.
- These files are adapted source, not pristine vendoring. They are not represented
  as hash-identical to the upstream blobs or as the complete upstream editor.
- Canvas additionally provides an application-owned, validated SVG viewBox camera:
  bounded zoom, Fit, captured pointer panning and keyboard controls. Camera and
  pointer state are instance-local and reset on code changes and teardown; no
  upstream Mermaid interaction bindings or additional dependencies are used.
- Canvas class navigation resolves only caller-owned generated class bindings to
  unique, current sanitized SVG node IDs. Application-owned keyboard and bounded
  pointer gestures use an in-memory identity map, with fail-closed fallback to
  outside class buttons and teardown invalidation; no Mermaid click bindings.

## Dependency Selection

Exact primary package versions come from upstream `package.json` and
`pnpm-lock.yaml` at the same commit. Their Git blob identities are
`0ee4b45f51537227ba5d43b66d9cb3a0418587c4` and
`19e3931dcae6a6dc230131f3d6f55c610ac0cb74`, respectively.
DOMPurify `3.4.17` is also resolved in that upstream lockfile and is made a direct
dependency here for the explicit SVG boundary. This app intentionally does not
copy the upstream manifest, lifecycle hooks, pnpm requirement or full editor stack.

## Built Dependency Notices

Production builds emit `THIRD_PARTY_LICENSES.txt` alongside this notice and
`LICENSE.upstream`. Distribute all three with the built app. The generated asset
records each non-dev `packages` entry in `package-lock.json`, its installed
package name/version and license metadata, the public npm tarball source URL,
the repository source URL supplied by its `package.json`, and actual root
`LICENSE*`, `LICENCE*`, `COPYING*` and `NOTICE*` regular-file contents
(case-insensitive). It includes locked production dependencies conservatively,
not only modules proven to survive bundling. Collection reads installed package
data only: it does not execute package code/hooks or fetch substitute licenses.

Mermaid and Svelte are MIT licensed; DOMPurify `3.4.17` declares
`(MPL-2.0 OR Apache-2.0)`, not MIT. The locked elkjs license declares
`EPL-2.0 OR GPL-3.0-or-later`; this distribution selects the **EPL-2.0** branch.
ELK.js source is available at <https://github.com/kieler/elkjs>, with the
underlying Eclipse Layout Kernel at <https://github.com/eclipse-elk/elk>.
Consult the repositories for the release corresponding to the recorded package
version. These choices do not relicense dependencies under the renderer's MIT
license; preserve the complete collected texts, including other attributions.

Collection rejects non-public-registry lock sources, unsafe paths, symlink path
components and symlink notice files. Each input file must be smaller than
256 KiB; aggregate input (including lock/package metadata) and emitted asset are
each limited to 4 MiB. There are at most 1,000 production entries, 1,000 collected
files in total, and 1,000 scanned root entries per package. Exceeding a bound or
failing to read a selected package/file fails the build. Missing nonempty root
license files produce both build warnings and explicit asset warnings; for
Mermaid, Svelte, DOMPurify and elkjs they fail the build instead.

This is preservation of available package-root notices, **not a guarantee of
complete legal compliance**. Embedded source headers, subdirectory licenses,
source availability and other license obligations still need review for the
actual distributed code and modifications. Warnings require distributor review;
metadata and source links are not substitutes for missing license texts.
