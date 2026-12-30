# Changelog

## 0.1.0

Mathscribe’s first release lets a Rust program evaluate a calculation and
publish the result from the same source. Change a parameter and replay the
calculation to update the worked equation, table and plot together.

- Evaluate scalar expressions and show the original formula and actual operands in LaTeX.
- Bind calculations to ordered JSON data or a finite range in a TOML document.
- Select rows and compute counts, extrema and means before rounding for display.
- Trace results back to their input records and replay a captured evaluation.
- Generate LaTeX, MathML, table cells, numeric series and annotations for a publisher.

The [Mathscribe skill](skills/mathscribe/SKILL.md) links to eight practical guides.
The [worked example](examples/publishing.rs) builds an offline HTML page.
It compares two interval thresholds in a harmonic series, then uses the
same API to calculate population growth rates.

Mathscribe requires Rust 1.95 or later and is distributed under the MIT licence.
