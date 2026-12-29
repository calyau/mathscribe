# Project 01 · Publish a calculation from a single source

**Status** · Proposed roadmap. Arc 01 is detailed and its first slice is prepared. Implementation and acceptance are outstanding. Subsequent arcs are outlines.

Read the [founding proposal](../artifacts/mathscribe-proposal.md), [technical design](design.md) and [project ledger](ledger.md). The source baseline is `calyau/mathscribe` at `2808c716164de0a5dd51db67e255ce1789c9c561` on `main`. It contains a README, MIT licence and Rust ignore rules. All deliverables go into the Rust repository through reviewed local source changes. The orphan planning branch holds the decisions and evidence.

## Definition of done

A downstream Rust author can load the chapter 65 example, compute a series, publish its definition and an actual numerical substitution, and ask for selected values, table cells and chart coordinates through one documented calculation. A change from 100 to 90 cents moves exactly the dependent outputs. An example outside music and a bounded domain work through the same public API. The packaged crate is usable independently of both plugins. The project ends with a verified local package and downstream demonstration. Publication is a later decision.

## Roadmap

| Arc | Uses | Capability delivered in the crate |
|---|---|---|
| [01 · Expressions and explanations](arc01-expressions/arc-plan.md) | Initial repository and scalar examples | A compiled scalar expression yields a value and LaTeX from the same meaning. A worked example shows the actual substitution. |
| 02 · Ordered data | Accepted expression and error contracts | Bind named fields and nested JSON, validate coordinates, support neighbours and return ordered series with lineage. Demonstrate all 32 intervals and all 33 raw rows. |
| 03 · Selection and aggregation | Ordered series and validity domains | Add predicates, first match, filters and simple reductions with mathematical descriptions. Expose selected operands and distinguish empty results. Demonstrate both piano questions. |
| 04 · Reusable documents | Bound definitions, predicates and scalar parameter overrides | Implement versioned TOML and a host data resolver, validate dependencies and produce a reproducible immutable evaluation. Include bounded generated domains. Ship the chapter fixture, provenance and a non-music example. |
| 05 · Publishing from Rust | Evaluated document and worked examples | Expose prose references, table projections, numerical series and selected annotations alongside LaTeX and MathML. Build a documented consumer using the packaged crate, replay parameter changes and reconcile all views. |

The first usable increment is Arc 01 Slice 01. An author can already evaluate and typeset a logarithmic ratio. Plan further slices when their inputs are accepted. A plugin may proceed against a specific accepted capability. Neither plugin is a prerequisite for this library.

## Boundaries and authority

Duncan owns scope, architecture changes, integration and release decisions. Default two-contributor workflow for project01. Sofie is CDC for design, instructions, independent slice review and continuity. Duncan relays the assignment to a separate implementing CC and returns CC's proposed result. Use `cdc-verification.md` for independent slice checks. Keep proposed changes separate from accepted or integrated results. An independent reviewer or Duncan checks arc composition. Project closure requires independent review and Duncan's decision. Escalate changed assumptions or contracts before affected work. No autonomous execution, push, tag or registry publication is implied.

The [design](design.md) defines exclusions. Richer Unicode input, CSV, user functions, general algebra and dimensional analysis remain possible later work. Each arc owns user documentation, examples, diagnostics and testing for the capability it introduces.

## Version History

- v1.0 · 2026-12-29 · Founding roadmap and staged acceptance from the harmonic-series experiment.
