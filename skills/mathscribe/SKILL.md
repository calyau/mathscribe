---
name: mathscribe
description: >-
  Author, integrate, explain and review calculations with the Mathscribe Rust
  crate. Use for Mathscribe TOML, ordered JSON and generated domains, worked
  LaTeX or MathML, reproducible results, tables and chart annotations.
  For general Rust style or standalone TeX questions, use the relevant
  language guidance instead.
license: MIT
metadata:
  version: "0.1.0"
---

# Mathscribe

Start with the question a reader should be able to answer. Which inputs are supplied, which quantities are calculated and which values can an author change? Use the smallest API that keeps the answer and its explanation together. Choose the relevant guide below. Each Rust fence is a complete program for Mathscribe 0.1.0, Rust 1.95, edition 2024.

## Choose a task

| If the task is to… | Start here |
|---|---|
| Calculate a value, show the actual substitution or choose an API | [01 · First calculation](../../docs/guides/01-first-calculation.md) |
| Write or review a schema-1 document, symbols, labels, units and mathematical style | [02 · Authoring style](../../docs/guides/02-authoring-style.md) |
| Bind irregular JSON observations, resolve paths or explain a missing row | [03 · Ordered data](../../docs/guides/03-ordered-data.md) |
| Select a first match, retain ties, filter a population or calculate a mean | [04 · Selection and aggregation](../../docs/guides/04-selection-aggregation.md) |
| Generate prose, tables, LaTeX, MathML or a clipped chart from one run | [05 · Publishing](../../docs/guides/05-publishing.md) |
| Change a parameter, refresh external data, reproduce or cache a run | [06 · Replay and provenance](../../docs/guides/06-replay-provenance.md) |
| Diagnose a surprising result, empty output, error or escaping problem | [07 · Diagnosis and review](../../docs/guides/07-diagnosis-review.md) |
| Turn a scientific question into a complete calculation and check an edit | [08 · A worked investigation](../../docs/guides/08-worked-investigation.md) |

## Working conventions

- Use `Expression` for scalar arithmetic, `SeriesCalculation` for Rust-defined bindings and reductions, and `Document` for an authored calculation with named definitions and selections. Confirm the installed version before applying a recipe to an older checkout.
- Keep input coordinates, zero-based positions and printed subscripts distinct. For adjacent measurements use the actual successor in coordinate order. A generated formula can have a different final domain.
- Select at full precision over the complete valid population. Format and clip views afterwards. Keep an empty match, a missing name and a failed calculation distinguishable.
- For a publisher, borrow `run.publication()`. Take the annotation, sentence values and worked coordinate from that run. A host chooses layout and reads files. The library supplies mathematical meaning and traceable values. Avoid assuming a Markdown fence, diagram renderer or command-line interface.
- When checking a change, name what should move and what should stay invariant. Report the actual checks and any untested rendering or platform assumptions.

**Pattern strengths.** MUST identifies a correctness or API constraint. SHOULD is a default with exceptions. CONSIDER offers a choice. AVOID identifies a shortcut that can mislead. Each guide ends with review questions or checks. Preserve the author’s preferred notation wherever the API permits it.

In a source checkout, `cargo run --locked --example publishing -- chapter.html` writes the [complete chapter](../../examples/publishing.rs) to the specified file. Choose a fresh output path. From a consuming project, follow [the first guide](../../docs/guides/01-first-calculation.md) instead.
