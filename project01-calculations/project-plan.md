# Project 01 · Publish a calculation from a single source

**Status · v1.2** · Arc 01 accepted and closed locally. Project 01 remains active. Subsequent arcs remain outlines awaiting their own authorization.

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

The following founding relay arrangement is superseded for Arc 01 only by the execution authorization below. Duncan owns scope, architecture changes, integration and release decisions. Default two-contributor workflow for project01. Sofie is CDC for design, instructions, independent slice review and continuity. Duncan relays the assignment to a separate implementing CC and returns CC's proposed result. Use `cdc-verification.md` for independent slice checks. Keep proposed changes separate from accepted or integrated results. An independent reviewer or Duncan checks arc composition. Project closure requires independent review and Duncan's decision. Escalate changed assumptions or contracts before affected work. No autonomous execution, push, tag or registry publication is implied.

The [design](design.md) defines exclusions. Richer Unicode input, CSV, user functions, general algebra and dimensional analysis remain possible later work. Each arc owns user documentation, examples, diagnostics and testing for the capability it introduces.

## Arc 01 execution authorization

Duncan explicitly requested “let’s dive into mathscribe in Autonomous Mode with CDC running 6.1 Sol High and CC running 6 Luna High, working the whole first arc in one go, no pausing (unless issues are encountered)”. The authorized endpoint is local Arc 01 closure, including all three slices, iterations, independent review, local commits, retrospectives and project bubble-up. This supersedes the founding relay and no-autonomous-execution language above within that endpoint. No additional push, PR, merge, publication, main edit or Arc 02 work is authorized.

| Role | Approved model and setting | Actual assignment |
|---|---|---|
| CDC and independent composition CDC | OpenAI gpt-6.1-sol, high | CDC context `/root/cdc` coordinates and reviews CC. A fresh context reviews arc composition. |
| CC | OpenAI gpt-6-luna, high | Separate implementing context dispatched by CDC through direct contributor tools. |

The source checkout is `/Users/oubiwann/lab/calyau/mathscribe`. CDC created `feature/scalar-expression` from clean `2808c716164de0a5dd51db67e255ce1789c9c561`. Planning remains the separate orphan branch at `.worktrees/planning`, inspected clean at `a1406526a4e42bdf71ee094781f1940c05203a4c`. The existing initial prompt was prepared and unissued when this authorization was recorded. CDC owns planning and its index. During a CC assignment, CC exclusively owns source and its index plus the named slice `closing-report.md` in planning. CDC makes no planning mutations during that handoff. CC commits only explicit source files and leaves its planning report for CDC to commit. Ownership returns on CC’s explicit completion or blocker report. Reviewer runs begin only after stable ownership returns.

The Two-Contributor Workflow remains active. CDC records slice review in `cdc-verification.md`. A fresh independent CDC context records arc composition in the arc closing report or its linked review record. Required independent gates and Duncan’s integration and project acceptance authority remain in force. Routine handoffs proceed directly. Existing five-pass iteration limits apply. All local commits include the Codex and Billo AI co-author trailers. The canonical collaboration-framework, Rust guidance, plans and per-scale ledgers govern execution. No automatic external pipeline is triggered by the authorized local work.

## Accepted local Arc 01 outcome

Arc 01 is closed at source `4a9875d291c8bbaabd49bd5ba6cb7e7061c33235` on `feature/scalar-expression`. All three planned slices and 23 child rows are done, with CDC slice review, fresh independent composition acceptance and completed slice/arc retrospectives. The [arc closing report](arc01-expressions/closing-report.md) and [independent gate](arc01-expressions/cdc-verification.md) establish this local outcome. Project P01 is done. P02–P10 remain open with their original larger guarantees.

The crate can calculate a scalar value, preserve its authored symbolic definition, substitute actual operands and render a named worked explanation with escaped metadata. A real external consumer of the extracted local package demonstrates both named contexts and changed inputs. The roadmap needs no capability or sequencing amendment. This accepted API is available for future authorized Arc 02 planning, whose detail remains unopened. Main integration, registry publication, release and project acceptance are still Duncan’s decisions. The Autonomous Mode endpoint has been reached and no contributor work remains active.

## Version History

- v1.0 · 2026-12-29 · Founding roadmap and staged acceptance from the harmonic-series experiment.

- v1.1 · 2026-12-29 · Duncan authorized Autonomous Mode through Arc 01. Recorded selected models, dedicated branch, stable ownership and unchanged external-action gates before implementation.

- v1.2 · 2026-12-29 · Arc 01 bubbled up after fresh independent composition acceptance at 4a9875d. P01 done, local package and external consumer verified, all closing retrospectives complete. Roadmap and future scope unchanged.
