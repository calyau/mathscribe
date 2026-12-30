# Arc 01 closing report

## Capability and accepted gate

The three planned slices deliver scalar values, authored symbolic notation, actual operand substitution and named metadata from one validated expression. All slices are independently accepted locally. Current source is `4a9875d291c8bbaabd49bd5ba6cb7e7061c33235` on `feature/scalar-expression`, based on main `2808c716164de0a5dd51db67e255ce1789c9c561`. CDC `/root/cdc` assembled this report on 2026-12-29. Fresh independent context `/root/cdc/composition` accepted all six arc criteria at this same source revision. Its actual checks, complete row reconciliation and verdict are recorded in [cdc-verification.md](cdc-verification.md). Local arc acceptance is complete. Main integration remains Duncan’s decision.

## Slice walk and findings

| Slice | Outcome | Accepted source | Independent record |
|---|---|---|---|
| 01 scalar | Delivered, eight rows done | afdc30918bc0663fb7a772db1b2ec649fa4e8cb5 | slice01-scalar/cdc-verification.md |
| 02 substitution | Delivered, seven rows done | bf4c242eac24262b9479f03ff71e916b725ebde1 | slice02-substitution/cdc-verification.md |
| 03 calculations | Delivered, eight rows done after iteration 01 | 4a9875d291c8bbaabd49bd5ba6cb7e7061c33235 | slice03-calculations/cdc-verification.md |

Slice 01 required a report-only correction for inventory and bubble-up completeness. Slice 02 needed no review correction. Slice 03 corrected a hardcoded standalone result display and added exact byte-boundary witnesses. Each finding has a preserved prompt, returned evidence and explicit acceptance disposition. No finding remains unresolved, and none required architecture, capability, sequence or scope changes. Implementation was by CC `/root/cdc/cc`, with CDC review and separate source/planning mutation ownership. No implementation was written by the coordinating CDC.

## Composition evidence assembled by CDC

CDC replayed all assigned final-source Cargo gates on Rust/Cargo 1.95.0. All passed, selecting 16 public integration tests and two doctests. The ratio example covers two named quantities, original and reversed inputs, stable symbolic base and original snapshot, raw 98.95459223036794 and worked 98.95 cents, and 3 growth doublings. Public tests cover zero division, unsupported functions, symbol/name separation, hostile metadata, signed values and precision. No invalid evaluation record is produced after a numeric error.

The clean local package lists 16 files and verifies the extracted build. Source, tests, example, README, consumer guide and licence match the checked package bytes. CDC executed the shipped consumer procedure in `/private/tmp/mathscribe-consumer.65gryj/consumer` with mathscribe from `/private/tmp/mathscribe-consumer.65gryj/mathscribe-0.1.0/Cargo.toml`, as checked by cargo metadata. It generated a separate lockfile and ran offline with all example assertions passing. These observations provide the assembled composition case for A04–A05. The fresh reviewer independently reproduced the shipped consumer in `/private/tmp/mathscribe-consumer.wPVEyo/consumer`, checked actual package identity and bytes, and added two external public-API composition tests for changed inputs to both quantities, old snapshots, units/base, failures, identity and escaping. All six arc rows and 23 child rows reconcile at the pinned source.

## Scope comparison and plan history

All three planned slices are delivered, and all 23 slice rows are done. No deliverable was dropped or deferred. The arc plan’s v1.1–v1.5 entries record Autonomous Mode authority, accepted baselines and routine slice progression. They do not change the promised capability. Source and user documentation are in the crate. Planning prompts, ledgers, returns, independent checks and mandatory retrospectives remain in the orphan planning worktree. No extra supporting artifact was needed. Temporary consumers are execution outputs with paths recorded in the canonical returns and verification records.

## Bubble-up to the project

The local source delivers the Expressions and explanations capability in roadmap Arc 01. The accepted primitive and named snapshot interfaces provide the numeric, notation, error and metadata contracts that Arc 02 can later consume. Ordered records, neighbour domains, selections, TOML, MathML, charting and registry publication remain future scope. The project ledger records P01 done with this independent gate. The roadmap remains unchanged.

The silent-drop comparison finds no missing Arc 01 capability. Main integration and release remain unperformed and separately authorized, as originally planned. Project acceptance and all later arc criteria remain open. The authorized endpoint is this arc, and no Arc 02 work will be opened. The [arc retrospective](cdc-retrospective.md) synthesizes all three completed child analyses and the independent gate. No closing retrospective is pending.

## Limitations

Validation covers this platform, local Rust/Cargo 1.95.0 and cached registry dependencies. It proves local package construction and an external path consumer, without asserting registry publication, remote CI, earlier compiler support or other platforms. Optional documentation/homepage/repository Cargo metadata is absent and produced a warning. Duncan owns integration and project acceptance. No arc finding or contributor action remains pending. The authorized local arc endpoint has been reached.

## Final arc row walk

| Row | Status | Final evidence |
|---|---|---|
| A01 | done | Reproduced child scalar acceptance and surviving final-source behavior, independently checked in cdc-verification.md. |
| A02 | done | Reproduced child immutable substitution acceptance and final-source behavior, independently checked in cdc-verification.md. |
| A03 | done | Reproduced named calculation and corrected package-consumer increment, independently checked in cdc-verification.md. |
| A04 | done | Reconciled fresh package consumer and two-quantity changed-input tests at 4a9875d, preserving trace, raw and rounded values, units and base. |
| A05 | done | Reproduced typed public failures, absent invalid records, presentation separation, escaped final text and non-musical growth example. |
| A06 | done | Reconciled fresh independent review of all source, all 23 child rows, all findings, package provenance and local integration state. |

The six opening arc rows equal the six final dispositions. No row is deferred or a no-op, and no finding remains unresolved. The fresh review assessed the assembled closure at planning b77eeef47c420ce9dcdbe6a6718fd5441c3cc4d3. CDC’s subsequent ledger/status/retrospective and project bubble-up updates record that verdict without changing source or acceptance criteria. These administrative updates are self-checked, with the independent evidence attributed to its actual reviewer and pinned inputs.
