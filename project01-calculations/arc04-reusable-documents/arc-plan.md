# Arc 04 · Reusable documents

**Status · v1.2** · Active. Slices01–02 are accepted locally; Slice03 is next. Source feature/reusable-documents starts at b872337c2b30d85983cf499832823dffcb99d227. Planning remains the canonical orphan worktree. [Project authorization](../project-plan.md#arc-04-execution-authorization), [design](../design.md), [ledger](ledger.md).

A Rust host loads one versioned TOML document, supplies data through its resolver, evaluates named dependent definitions and selections, and retains an immutable replayable result with complete provenance. The unchanged original chapter specimen is a required user input. Bounded inclusive generated domains and an unrelated measurement must use the same meaning. This is a local candidate capability, not a release or project acceptance.

## Slice breakdown

| Slice | Useful increment | Dependencies |
|---|---|---|
| 01 · authored-documents | Parse schema 1, retain original source and expression locations, resolve host data relative to document location, compile named arithmetic/predicates and ordered definitions, evaluate the unchanged specimen and expose owned structured results and truthful symbols. Docs, public tests and a runnable host example land with it. | Accepted Arc 03 owners. |
| 02 · bounded-replay | Add bounded inclusive integer domains and immutable replay, effective overrides and complete document/data/dependency/display provenance. Exercise generated 1..128, dependency narrowing, changed content and unrelated measurement. | Accepted Slice 01. |
| 03 · chapter-package | Reconcile the complete original fixture, actual 100→90 edit, invariant repeated key, full ideal comparison and changed inputs through a shipped consumer of the extracted package. Finish user documentation and composition regressions. | Accepted Slices 01–02. |

The third slice owns the full package proof, not delayed API wiring. Every increment has its native tests/docs/example. Arc 05 owns prose-reference/table/chart publishing adapters and MathML. No such adapter, plugin dependency, music interpretation, symbolic simplifier, CSV, user function or general scripting enters this arc.

## Architecture and binding decisions

The lifecycle remains authored source → validated meaning → immutable run. TOML is a frontend to the existing finite scalar expression tree, arithmetic visitor, comparison enum and exact bounded reduction owner. Source text and original groups/literals remain attached to the frontend's compiled representation. Do not flatten dependent expressions into one tree because that would change rounding, reuse and failure order. Evaluate each named derived definition once in deterministic topological order, using already evaluated columns by coordinate and retaining their dependency provenance. A dependent domain is the intersection of valid referenced coordinates; next(column) shifts within that column's ordered valid domain and reduces it by one. A missing required field or invalid arithmetic aborts the entire run. No partial result or silent skipping.

Schema 1 uses the original data/parameters/symbols/derive/select structure unchanged. All unknown properties and wrong types reject. Parameters are finite scalar numbers. Derive definitions are numeric columns over the data domain, even for constant expressions. Select first strings are predicates with exactly one supported comparison between numeric expressions; retain the complete matching population as well as first/absence. The six accepted comparisons and result/operand semantics remain shared. Numeric use of a selection is a type error, not an implicit coordinate. Definitions may refer forward to numeric derived names. Stable topological order breaks independent ties in authored order. Cycles report a named path. Reject duplicate names, parameter/derive/selection collisions, reserved next/log2 names and shadowing of actual data fields. Presentation symbols never redirect bindings.

Document IDs and selection IDs follow the existing ASCII identifier contract. Arithmetic references are dotted ASCII paths or simple underscore-bearing names, not presentation symbols. Operators/functions retain the accepted grammar, plus next(name) as a typed ordered reference. next takes one field or derived-column name, not an arbitrary expression or scalar parameter. Maximum document 65,536 UTF-8 bytes, 64 total named derive/select definitions, 64 parameters, 128 symbols, dependency depth 32, 52 distinct numeric slots per expression, and existing 4096-byte/64-group/64-operator expression caps. Check counts/depth before recursion/allocation. Data remains 1 MiB/4096 records/depth64 and exact checked binary64. All admitted dependent evaluation remains bounded by these caps.

The host resolver receives both the calculation's supplied location and authored source reference. The library does no filesystem/network I/O. A request exposes the document-relative joined path for a host to canonicalize against its own permitted root. Host denial and read failure are contextual typed errors. A host can resolve virtual locations. Include a real filesystem example that canonicalizes document.parent()/reference and rejects escapes from its explicitly supplied root; do not reject the original ../data reference merely for containing .. . Document bytes and resolver-supplied exact data bytes are owned before evaluation. Later resolver/content changes cannot alter successful old results.

Symbols accept a single ASCII letter or the explicitly supported Greek τ, plus the existing optional 1–16 ASCII alphanumeric subscript. Emit τ as \tau with a safe token boundary. n_s and n_r are structured subscripts. Unspecified names render as escaped text. Index uses the supplied coordinate symbol and n+1 only under the accepted validated unit-step condition, otherwise successor. Render definition, predicate and worked rows from validated meaning and actual operands. Preserve full precision and source/coordinate/original-position lineage. Text is escaped at LaTeX output. Units are labels only.

Slice 02 will add a mutually exclusive [domain] with variable/start/end/step, all safe integers, positive step and checked inclusive count <=4096 before allocation. Start<=end, exact endpoint inclusion when reachable, no requirement that the step divide the span. Reject both data and domain or neither. Use generated ordered rows behind the same numeric/ordering boundary, explicit generated provenance and no fake external source. The generated 1..128 ideal interval expression is 1200 * log2((n + 1) / n), with 128 results, and every first 32 compared to JSON within1e-9 cents.

## Verification and ownership

Native gates at each source candidate are fmt --check, cargo check/test --offline --locked, Clippy all targets with warnings denied and rustdoc with warnings denied. Run every existing example and the new examples affected. Slice 03 checks package list/build, byte correspondence including original/normalized manifests and VCS identity, and executes the complete shipped consumer procedure unchanged outside checkout with its own lockfile and metadata. Prior scalar/ordered/selection package programs remain usable. Independent CDC slice review checks actual complete affected modules and public behavior, not only CC's report. A fresh no-history selected-model context gates arc composition. All child retrospectives and arc retrospective precede final P04 update. No remote action or Arc05 advancement.

## Version History

- v1.0 · 2026-12-29 · Opened the complete authorized arc as three useful increments. Grounded the frontend in the original specimen and accepted owners, with explicit limits, host boundary and package gate.

- v1.1 · 2026-12-29 · Slice01 closed with eight rows, two preserved refinements and complete retrospective. Actual-coordinate notation and private row handles strengthen the original contract. Scope and three-slice sequence unchanged.

- v1.2 · 2026-12-29 · Slice02 accepted at `732842d328e771d15f125e49a4cb63831a97976e` with full bounded domain, replay/provenance/display and non-music evidence. One evidence-only extent completion preserved. Scope and three-slice sequence unchanged.
