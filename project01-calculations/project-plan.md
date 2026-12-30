# Project 01 · Publish a calculation from a single source

**Closed · v1.13 · 30 December 2026** · Duncan [formally accepted](closing-report.md#operator-decision) all five arcs on main at `b5e3a69`. P01–P10 are done. The [independent review](closing-report.md#independent-project-reproduction) and [retrospective](cdc-retrospective.md) are complete. Previously only Duncan’s P10 decision remained open.

Read the [founding proposal](../artifacts/mathscribe-proposal.md), [technical design](design.md) and [project ledger](ledger.md). The founding source baseline was `calyau/mathscribe` at `2808c716164de0a5dd51db67e255ce1789c9c561` on `main`. That founding revision contained a README, MIT licence and Rust ignore rules. All deliverables go into the Rust repository through reviewed local source changes. The orphan planning branch holds the decisions and evidence.

## Definition of done

A downstream Rust author can load the chapter 65 example, compute a series, publish its definition and an actual numerical substitution, and ask for selected values, table cells and chart coordinates through one documented calculation. A change from 100 to 90 cents moves exactly the dependent outputs. An example outside music and a bounded domain work through the same public API. The packaged crate is usable independently of both plugins. The project ends with a verified local package and downstream demonstration. Publication is a later decision.

## Roadmap

| Arc | Uses | Capability delivered in the crate |
|---|---|---|
| [01 · Expressions and explanations](arc01-expressions/arc-plan.md) | Initial repository and scalar examples | A compiled scalar expression yields a value and LaTeX from the same meaning. A worked example shows the actual substitution. |
| [02 · Ordered data](arc02-ordered-data/arc-plan.md) | Accepted expression and error contracts | Bind named fields and nested JSON, validate coordinates, support neighbours and return ordered series with lineage. Demonstrate all 32 intervals and all 33 raw rows. |
| [03 · Selection and aggregation](arc03-selection-aggregation/arc-plan.md) | Ordered series and validity domains | Add predicates, first match, filters and simple reductions with mathematical descriptions. Expose selected operands and distinguish empty results. Demonstrate both piano questions. |
| [04 · Reusable documents](arc04-reusable-documents/arc-plan.md) | Bound definitions, predicates and scalar parameter overrides | Implement versioned TOML and a host data resolver, validate dependencies and produce a reproducible immutable evaluation. Include bounded generated domains. Ship the chapter fixture, provenance and a non-music example. |
| [05 · Publishing from Rust](arc05-publishing/arc-plan.md) | Evaluated document and worked examples | Expose prose references, table projections, numerical series and selected annotations alongside LaTeX and MathML. Build a documented consumer using the packaged crate, replay parameter changes and reconcile all views. |

The first usable increment is Arc 01 Slice 01. An author can already evaluate and typeset a logarithmic ratio. Plan further slices when their inputs are accepted. A plugin may proceed against a specific accepted capability. Neither plugin is a prerequisite for this library.

## Boundaries and authority

The following founding relay arrangement is superseded within each explicitly authorized arc by its execution authorization below. Duncan owns scope, architecture changes, integration and release decisions. Default two-contributor workflow for project01. Sofie is CDC for design, instructions, independent slice review and continuity. Duncan relays the assignment to a separate implementing CC and returns CC's proposed result. Use `cdc-verification.md` for independent slice checks. Keep proposed changes separate from accepted or integrated results. An independent reviewer or Duncan checks arc composition. Project closure requires independent review and Duncan's decision. Escalate changed assumptions or contracts before affected work. No autonomous execution, push, tag or registry publication is implied.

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

The crate can calculate a scalar value, preserve its authored symbolic definition, substitute actual operands and render a named worked explanation with escaped metadata. A real external consumer of the extracted local package demonstrates both named contexts and changed inputs. The roadmap needs no capability or sequencing amendment. This accepted API is available for future authorized Arc 02 planning, whose detail remains unopened. Main integration, registry publication, release and project acceptance are still Duncan’s decisions. The Arc 01 Autonomous Mode endpoint was reached and its contributor assignments completed. The new Arc 02 authorization below governs current work.

## Arc 02 execution authorization

Duncan explicitly requested “let’s push both the feature and planning branches, and then let’s dive into Arc 02 in Autonomous Mode, same models and settings as Arc 01, all the way through without pausing unless we hit issues”. The Operator relay pushed and verified feature/scalar-expression at `4a9875d291c8bbaabd49bd5ba6cb7e7061c33235` and planning at `c09d33acfdf833936ba897372bf8136a61961f5c` before this execution. CDC inspected clean worktrees and created `feature/ordered-data` from that accepted source. Main remains `2808c716164de0a5dd51db67e255ce1789c9c561`.

The authorized endpoint is complete local Arc 02, including architecture and slice planning, implementation, bounded corrections, independent reviews, local commits, all slice/arc retrospectives and project P02 bubble-up. No further push, merge, PR, main edit, publication or Arc 03 work is authorized. This supersedes prior arc-specific execution limits only for the new approved endpoint. Project acceptance and integration remain Duncan’s decisions.

| Role | Explicitly approved model/settings | Context and authority |
|---|---|---|
| CDC | OpenAI gpt-6.1-sol high | `/root/cdc` owns architecture, planning, slice review and arc assembly. |
| CC | OpenAI gpt-6-luna high | `/root/cdc/cc` implements preserved assignments. |
| Fresh composition CDC | OpenAI gpt-6.1-sol high | A new no-history context will independently review the assembled arc at its final gate. |

Use the Two-Contributor Workflow with direct Autonomous Mode handoffs. CDC owns planning/index. During each issued assignment CC exclusively owns source/index and only that slice’s closing-report.md in planning, with CDC planning mutations suspended until explicit ownership return. A fresh arc reviewer will own only its verification record and generated build outputs while CDC suspends planning writes. Independent slice verification uses cdc-verification.md. Preserve every issued prompt, correction and failed attempt. Existing five-pass limits apply. Every local commit includes both established Codex and Billo AI co-author trailers. Local commands trigger no publishing pipeline. Revalidate state on each handoff.

Arc 01’s recommendations apply to authoring and review. Every displayed data line derives from its actual value and metadata, exact boundary witnesses name byte counts, full affected modules are inspected after edits, return contracts name inventory and all three bubble-up questions, and real package consumers establish the distribution boundary. Parent CDC explicitly confirmed typed field bindings for Arc 02 and required the path to author-style next(frequency_hz) in Arc 04 to remain recorded. It also required original binary64 numeric fidelity across all nested fixture values, lineage before/after reordering and justified unit-step versus irregular successor notation.

## Accepted local Arc 02 outcome

Arc 02 is closed at source `cab904a18712722c625e549c5a0cb4f52385b996` on feature/ordered-data after all three planned slices, 24 child rows and seven arc criteria. CDC slice review, fresh independent composition, all three slice retrospectives and the arc retrospective are complete. The [arc closure](arc02-ordered-data/closing-report.md) and [fresh independent gate](arc02-ordered-data/cdc-verification.md) establish the local outcome. P02 is done alongside P01, while P03–P10 retain their original larger open guarantees.

The crate ingests bounded immutable JSON with exact producer numeric values, validates unique ordered coordinates and steps, and binds current/successor fields to the preserved scalar evaluator. All 33 raw/current rows, 297 numeric bits and 32 independently checked intervals compose through explicit operand provenance and an actual extracted-package consumer, including the unrelated measurement. Full permutation, local content changes, label/whitespace identity and later failures preserve old snapshots. Source schema/version labels remain explicit host metadata.

The roadmap needs no scope or sequencing change. Typed Rust next bindings remain the meaning for the planned Arc 04 author-style next(frequency_hz) frontend. Main integration, registry publication and project acceptance remain Duncan’s decisions. This Arc 02 authorization has reached its local endpoint. No Arc 03 work is opened and no contributor assignment remains active.

## Arc 03 execution authorization

Duncan requested “let's get everything merged to main and then push that and planning branches, and then let's dive into Arc 03 in Autonomous Mode, same models and settings as Arc 02, all the way through without pausing unless we hit issues”. The external relay fast-forwarded main and verified source `cab904a18712722c625e549c5a0cb4f52385b996` and planning `ef745775177ec12c342fbe41f960a82245b64ffe` pushes. CDC inspected clean worktrees and created feature/selection-aggregation from main before implementation. Historical arc closure records retain their original integration facts.

The authorized endpoint is complete local Arc 03: plans, slices, corrections, independent verification, local commits, retrospectives and P03 bubble-up. No further push, PR, merge, publication, main edit or Arc 04 work is authorized. The existing project integration/release and acceptance gates remain Duncan's decisions.

| Role | Explicitly approved provider/model/settings | Assignment |
|---|---|---|
| CDC | OpenAI gpt-6.1-sol high | /root/cdc03 coordinates design, slice review and assembly. |
| CC | OpenAI gpt-6-luna high | Separate no-history /root/cdc03/cc implements preserved prompts. |
| Fresh composition CDC | OpenAI gpt-6.1-sol high | Fresh no-history context reviews the assembled arc. |

Two-Contributor Workflow, direct handoffs and Expedited Mode apply. Source checkout is /Users/oubiwann/lab/calyau/mathscribe; canonical orphan planning is .worktrees/planning. CDC owns planning/index. During each CC assignment CC exclusively owns source/index and that slice's closing-report.md; CDC suspends planning writes until explicit release. Fresh composition review owns its verification record and build/temporary outputs while CDC suspends planning writes. No local command triggers an external pipeline. Use cdc-verification.md for independent slice/arc evidence, preserve every issued prompt and all findings, retain five-pass limits and include Codex plus Billo AI co-author trailers on every local commit. Prior retrospective lessons remain binding: derive commit identities directly from Git, print actual values/metadata, inspect full affected modules, retain exact boundary witnesses and all three bubble-up answers, and run an actual extracted-package consumer.

## Accepted local Arc 03 outcome

Arc 03 is closed at source `b872337c2b30d85983cf499832823dffcb99d227` on feature/selection-aggregation after all three planned slices and 22 child rows, independent slice review, a fresh independent composition gate and all required slice/arc retrospectives. The [arc closure](arc03-selection-aggregation/closing-report.md), [fresh verification](arc03-selection-aggregation/cdc-verification.md) and [retrospective](arc03-selection-aggregation/cdc-retrospective.md) establish this local outcome. P03 is done alongside P01/P02. P04–P10 retain their original larger open guarantees.

The crate compares unrounded results or bound operands, returns owned selected rows with original lineage, exposes first match or explicit absence, and computes count, first-coordinate extrema and correctly rounded mean over explicit populations. Mathematical descriptions share that typed meaning. Actual package use answers both C2 questions: 100 → 90 cents moves 17/18 at 98.95 to 19/20 at 88.80, while the first equal key remains 22/23, MIDI 90, with supplied F♯6 names. Cropping and display rounding leave the global query unchanged. An unrelated sensor uses the same API. Exact bounded accumulation preserves representable cancellation residuals and subnormal rounding; no music inference or second evaluator entered the library.

The roadmap needs no capability or sequencing change. Arc 04's eventual author frontend will map to the accepted typed bindings/predicates; its detail remains unopened. The four earlier Arc 03 planning commits preserve both textual co-author lines but only their final paragraph parses as a Git trailer; the fresh review and retrospective record the explicit preserve-history disposition and adjacent verified closure block. No referenced assignment history was rewritten. Main integration of this new candidate, remote actions, publication and project acceptance remain Duncan's decisions. The authorized local Arc 03 endpoint is reached and no contributor assignment remains active.

## Arc 04 execution authorization

Duncan requested “Fantastic!! :-D Okay, let's merge Arc 03 to main, push main and planning, and then dive into Arc 04 in Autonomous Mode, same models and settings as Arc 03, all the way through without pausing unless we hit issues :-)”. The relay verified main at `b872337c2b30d85983cf499832823dffcb99d227` and planning at `a573042e83ee129bd34bda606814ff3936a3ba18`. CDC inspected both clean and created `feature/reusable-documents` from main before implementation.

The endpoint is complete local Arc 04, including architecture and serial slice planning, implementation, bounded corrections, independent reviews, source/planning commits, actual extracted-package use, all slice/arc retrospectives and P04 bubble-up. No further push, PR, merge, publication, main edit or Arc 05 work is authorized. Previous arc limits are historical within their completed endpoints. Duncan retains integration, release and project acceptance authority.

| Role | Explicitly approved provider/model/settings | Assignment |
|---|---|---|
| CDC | OpenAI gpt-6.1-sol high | /root/cdc04 coordinates architecture, planning, slice review and assembly. |
| CC | OpenAI gpt-6-luna high | Separate no-history /root/cdc04/cc implements preserved prompts. |
| Fresh composition CDC | OpenAI gpt-6.1-sol high | Fresh no-history context independently reviews complete Arc 04 composition. |

Two contributors with direct Autonomous Mode handoffs and Expedited Mode. Source is /Users/oubiwann/lab/calyau/mathscribe. Canonical orphan planning is .worktrees/planning. CDC owns planning/index, except that during an issued CC assignment CC exclusively owns source/index and its named slice closing-report.md and CDC suspends all planning mutation. Ownership returns explicitly on completion/blocker. A fresh reviewer owns only its verification record plus build/temporary outputs while CDC suspends planning writes. Independent slice and arc records use cdc-verification.md. Preserve all issued prompts, findings and five-pass limits. Every commit must have adjacent Codex and Billo AI trailers in one paragraph, verified with Git's trailer parser. Derive identities from Git. No authorized local command triggers an external pipeline.

The accepted typed evaluator, JSON numeric fidelity, ordering, comparisons and exact bounded mean remain owners of meaning. The new frontend may add mapping and document orchestration, not a competing arithmetic/comparison/reduction implementation. The unchanged founding TOML must work, including dotted midi.number, next(frequency_hz) and symbols n, f, m, τ, I, n_s, n_r. The arc plan details delivery without narrowing the roadmap or original example. Prior recommendations apply to actual printed data, full affected module review, discriminating tests, stable ownership, exact boundary witnesses, complete row and bubble-up accounting, package identity and preserved history.

## Accepted local Arc 04 outcome

Arc 04 is closed at source `ed25dfda409ef9ce26cc2f3ac39453cffd4ed739` on `feature/reusable-documents`. All three slices, 24 child criteria and eight arc criteria are done after independent slice review, a fresh composition gate and all required retrospectives. The [arc close](arc04-reusable-documents/closing-report.md), [fresh verification](arc04-reusable-documents/cdc-verification.md) and [retrospective](arc04-reusable-documents/cdc-retrospective.md) establish this local result. P04 is done alongside P01–P03. P05–P10 retain their original open guarantees.

The crate loads schema 1 TOML through a host-controlled document-relative resolver, validates ordered named dependencies and evaluates the unchanged original chapter document. Source text, typed operand origins and immutable replay provenance remain attached to each run. Effective parameter overrides, bounded inclusive generated domains and the unrelated population example share the accepted arithmetic, comparison and exact mean owners. Original symbols and actual-coordinate worked notation are preserved.

Current evidence includes 66 integration tests, six doctests, seven examples and four unchanged consumer procedures through actual extracted packages. Full checks cover 33 original rows, 297 numeric bits, 32 physical intervals, all 128 ideal values and complete selected populations. The actual 100→90 source edit moves first 17/18 at 98.95 cents to 19/20 at 88.80 cents. First repeated pair 22/23 remains MIDI 90 with supplied F♯6 names. The full ideal comparison has maximum absolute error 3.694822225952521e-13 cents, within the required 1e-9 tolerance.

No capability or sequence change is needed, and nothing promised for Arc 04 is deferred. Historical intake deviations and repaired findings remain explicit in the linked records. Final readable summaries supersede the pending assembly without rewriting issued assignments. Main remains `b872337c2b30d85983cf499832823dffcb99d227`. This local endpoint authorizes no further integration, remote action or Arc 05 work, and no contributor assignment remains active. Duncan retains release and project acceptance authority. Evidence remains limited to the local Rust/Cargo 1.95 host and bounded finite binary64 contract. Publishing views, remote CI, registry publication and project acceptance remain open.

## Arc 05 execution authorization

Duncan requested “Fantastic!! :-D Okay, let's merge Arc 04 to main, push main and planning, and then dive into Arc 05 in Autonomous Mode, same models and settings as Arc 04, all the way through without pausing unless we hit issues :-)”. The relay verified main `ed25dfda409ef9ce26cc2f3ac39453cffd4ed739` and planning `b80a814efaee8bc96685c4277b05cd0b6f7e39f2` on the remote. CDC inspected both clean and created `feature/publishing` from main before implementation.

The endpoint is complete local Arc 05, including serial usable slices, corrections, independent review, local commits, real package consumers, closing retrospectives and P05 bubble-up. No further push, PR, merge, publication, main edits or changes to other repositories are authorized. Independent project composition and Duncan's sign-off remain separate gates. P06–P10 retain their original guarantees and remain open after arc completion pending their project-scale review. Arc evidence will be linked for that review.

| Role | Explicitly approved model and settings | Context / responsibility |
|---|---|---|
| CDC | OpenAI gpt-6.1-sol high | /root/cdc05: architecture, plans, independent slice review and assembly. |
| CC | OpenAI gpt-6-luna high | /root/cdc05/cc: implementation under preserved prompts. |
| Fresh composition CDC | OpenAI gpt-6.1-sol high | Separate no-history context for the final independent arc gate. |

Two-Contributor Workflow, direct Autonomous Mode handoffs and Expedited Mode apply. Source is `/Users/oubiwann/lab/calyau/mathscribe`; orphan planning is `.worktrees/planning`. CDC owns planning/index. During each CC handoff CC exclusively owns source/index and that slice's closing-report.md in planning, while CDC suspends planning writes. Ownership returns explicitly. Fresh review owns only its verification record and build/temporary outputs while CDC suspends writes. Use cdc-verification.md for independent slice/arc evidence. Preserve all issued prompts and findings, with the existing five-pass limit. Derive commit IDs from Git. Every local commit has adjacent Codex and Billo AI co-author trailers in one paragraph, verified by Git's parser. Writes to this repository require sandbox escalation in this environment; existing authorization covers these local edits. Local Cargo/Git commands trigger no external pipeline.

The accepted evaluator, immutable data, comparison, exact mean and captured replay remain owners of meaning. Publishing projects the same evaluated run into structured references, table cells, numeric series and annotations. Direct MathML walks the typed expression tree and bound references; it does not recover numbers or meaning from displayed TeX. Keep numeric precision separate from view formatting and preserve raw/derived lineage, truthful valid domains, global selections and hidden successors. No mdBook, Plotters or music dependency enters the library. The [Arc 04 retrospective](arc04-reusable-documents/cdc-retrospective.md) informs concrete point-of-use checks, bounded intake, complete worked forms, full affected-module review and actual package use.

## Accepted local Arc 05 outcome

Arc 05 is closed at source `b5e3a69291c853e399bf307c0e43ce043c6019a0` on `feature/publishing`. All three slices, 23 child criteria and eight arc criteria are done after independent slice review, a fresh no-history composition gate and all required retrospectives. The [arc close](arc05-publishing/closing-report.md), [fresh independent gate](arc05-publishing/cdc-verification.md) and [arc retrospective](arc05-publishing/cdc-retrospective.md) establish this local result. P05 is done alongside P01–P04. P06–P10 retain their original separate project-scale guarantees and acceptance gates.

One immutable evaluated authored document now supplies typed prose/cell/table references, raw and derived projections, unrounded numeric series, global annotations with lineage and actual mathematical explanations in LaTeX and direct typed-tree MathML. Rounding and clipping preserve full meaning, domain and hidden successor. No displayed-output parser, competing numeric owner, concrete publisher or music dependency was added. The actual packaged Rust consumer emits a self-contained offline HTML reading with native MathML, an accessible SVG and semantic tables.

Both CDC and a fresh reviewer reproduced 78 integration tests, six doctests, ten examples and all five unchanged external consumer procedures. The fresh probe covers all 297 original numeric witnesses through three public view APIs across original/edit/replay, complete 33/32 populations and origins, all 128 ideal values and 32 physical comparisons. The actual 100→90 authored edit moves 17/18 at 98.95 to 19/20 at 88.80, while repeated 22/23 MIDI 90/F♯6 stays fixed. Viewport 20–24 retains source 25. Generated/nonmusical reuse, precision, replay, errors and explicit emptiness pass. The full 61-file/63-member archive and normalized/source metadata reconcile.

Native WebKit checks at desktop and narrow widths confirm actual rendering and reachable results, including the repaired explicit unit separator. Wording/layout/unit-space findings are closed, and historical intake/count/report-clarity issues remain honestly dispositioned. No capability is missing or deferred, and no new arc or roadmap change is needed. Main remains the integrated Arc 04 revision. No further remote, integration or release action occurred. Local Arc 05 authority has reached its endpoint and all contributor mutation ownership is released. Independent project composition and Duncan’s sign-off remain pending; local arc acceptance does not close P06–P10 or publish the crate.

## Project review and decision

On 30 December 2026 Duncan requested integration of Arc 05, the main and planning pushes and project close-out. GitHub confirmed main `b5e3a69291c853e399bf307c0e43ce043c6019a0` and planning `21b68a09b7aad82c0e53c05e16a6781bac0c48ba` after the atomic push. Earlier arc endpoints and integration statements describe their respective dates.

The following arrangements applied to the independent review before formal acceptance. Use the existing two-contributor project gate. Sofie (`/root`) assembles the [project report](closing-report.md), maintains this planning worktree and checks the original contract. The source remains fixed on clean main. The implementing contributors are recorded in the five arc plans. A fresh context (`/root/project_reproduction`) independently checks the assembly against the commits, source and a new downstream execution, with temporary build outputs only. Attribute that reproduction in the report. No new implementation arc is started. Preserve the separate project retrospective and Duncan’s explicit P10 decision. This local review does not authorize another push, a release or plugin work.

## Project review outcome

The external package and a separate clean reproduction satisfied the original calculation, edit, reuse, replay and failure checks. The [independent observations](closing-report.md#independent-project-reproduction) cover the assembly at `41ccd68`. The [findings and acceptance record](closing-report.md#findings-and-acceptance) identifies remaining decisions and owners. No remediation arc or scope change is indicated. Duncan’s subsequent acceptance closes Project 01. Release preparation follows separately.

## Version History

- v1.0 · 2026-12-29 · Founding roadmap and staged acceptance from the harmonic-series experiment.

- v1.1 · 2026-12-29 · Duncan authorized Autonomous Mode through Arc 01. Recorded selected models, dedicated branch, stable ownership and unchanged external-action gates before implementation.

- v1.2 · 2026-12-29 · Arc 01 bubbled up after fresh independent composition acceptance at 4a9875d. P01 done, local package and external consumer verified, all closing retrospectives complete. Roadmap and future scope unchanged.

- v1.3 · 2026-12-29 · Duncan authorized full local Arc 02 after both prior branches were pushed. Recorded unchanged selected models, dedicated ordered-data branch, ownership, independent gates and preservation recommendations.

- v1.4 · 2026-12-29 · Arc 02 bubbled up after fresh independent composition at cab904a18712722c625e549c5a0cb4f52385b996. P02 done, all closing retrospectives complete and source/package/provenance evidence reconciled. Roadmap and later scope remain unchanged.

- v1.5 · 2026-12-29 · Duncan integrated and pushed both prior arcs, then authorized local Arc 03 with unchanged selected models and settings. Recorded source, ownership and unchanged external-action gates.

- v1.6 · 2026-12-29 · Arc 03 bubbled up after fresh independent composition at b872337c2b30d85983cf499832823dffcb99d227. P03 done, all closing retrospectives and seven arc rows complete; prior integrated outcomes clarified. Preserved planning trailer formatting history under explicit disposition. Roadmap and future scope unchanged.

- v1.7 · 2026-12-29 · Duncan integrated and pushed Arc 03, then authorized full local Arc 04 with unchanged approved models. Recorded dedicated branch, serial ownership and external-action boundary before execution.

- v1.8 · 2026-12-30 · Arc 04 bubbled up after fresh independent composition accepted `ed25dfda409ef9ce26cc2f3ac39453cffd4ed739`. P04 done, all 24 child and eight arc criteria reconciled, and all retrospectives complete. Clarified founding baseline and final reader-facing status. Preserved issued history. No scope or sequence change, and Arc 05 remains unopened.

- v1.9 · 2026-12-30 · Duncan integrated and pushed Arc 04, then authorized complete local Arc 05 with unchanged role models/settings. Recorded dedicated branch, serial ownership, direct typed MathML and unchanged independent project/release gates before implementation.

- v1.10 · 2026-12-30 · Arc 05 bubbled up after fresh independent composition accepted b5e3a69291c853e399bf307c0e43ce043c6019a0. P05 done; all 23 child/eight arc rows and retrospectives complete. Linked evidence for still-open P06–P10, with independent project/Duncan gates preserved. No roadmap change or further integration/publication.

- v1.11 · 2026-12-30 · Integrated Arc 05 and opened the original project gate after both remote revisions were verified. No change to the definition of done.

- v1.12 · 2026-12-30 · Recorded independent reproduction of the integrated five-arc result, P06–P09 dispositions and the project retrospective. P10 retains Duncan’s decision.

- v1.13 · 2026-12-30 · Duncan formally accepted the integrated result after independent review. Closed P10 and the project with the original ten criteria intact.
