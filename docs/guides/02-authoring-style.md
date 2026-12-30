# 02 · A style guide for mathematical documents

A reader sees `I`. A colleague editing the calculation sees `interval`. The data producer might supply `frequency_hz`. Give each its own job so that renaming a printed symbol cannot redirect the calculation.

## MS-04 · SHOULD · Write for the next author

This [runnable program](01-first-calculation.md) contains a complete schema-1 document. The text between the Rust raw string delimiters can also be saved as `ideal.toml`.

```rust
use mathscribe::{Document, ValueRef};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = r#"
schema = 1
id = "ideal"

[domain]
variable = "n"
start = 1
end = 32
step = 1

[parameters]
threshold = 100

[symbols]
n = "n"
interval = "I"
threshold = "τ"

[derive.interval]
expression = "1200 * log2((n + 1) / n)"
description = "Interval from harmonic n to the next harmonic"
unit = "cents"

[select.below]
first = "interval < threshold"
symbol = "n_s"
"#;
    let run = Document::parse("ideal.toml", source)?.evaluate_generated(&[])?;
    let views = run.publication();
    let index = views.resolve(ValueRef::SelectedCoordinate("below"))?;
    assert_eq!(index.text(), "17");
    println!("{}", views.equation("interval")?.latex());
    println!("{}", views.selection("below")?.latex());
    Ok(())
}
```

**Idiom.** Use `interval` as the binding, `I` as its appearance and `cents` as its unit. Give the selection a name that still fits when the parameter changes.

**Avoid.** A selector named `below_100` and a prose label “less than a semitone” both become misleading at 90 cents. Read `ValueRef::Parameter("threshold")` when composing the sentence.

## MS-05 · MUST · Separate syntax, meaning and typography

| Concern | Write | Tempting mistake and consequence |
|---|---|---|
| Data path in an expression | `midi.number` | `m` refers to a different binding even when it is the printed symbol. |
| Key in the TOML symbols table | `"midi.number" = "m"` | Bare `midi.number` creates nested TOML keys. |
| Indexed presentation | `symbol = "n_s"` | A TeX command or a braced subscript may fail validation. |
| Arithmetic | `1200 * log2(b / a)` | `1200 * log2(b) / a` changes what is inside the logarithm. |
| Physical units | Compute metres from centimetres with `length_cm / 100` and label the result | Attaching `unit = "m"` to centimetres leaves the number unchanged. |
| Editable threshold | Declare it in `[parameters]` and reference it in `first` | A literal in the predicate ignores replay overrides. |

The grammar is deliberately small. Decimal numbers, named paths, parentheses, arithmetic, `log2` and `next(name)` cover the document expressions. A selection adds a comparison between two expressions. Use `==` for equality. TOML's single `=` assigns the string containing the comparison.

## MS-06 · SHOULD · Make the domain visible

Choose exactly one source. A generated `[domain]` uses inclusive bounds, a positive step and at most 4,096 reachable coordinates. A `[data]` section uses host-supplied JSON. Put parameters before their first use and introduce derived quantities in reading order. Forward references are supported. Cycles and conflicting names are errors.

**Idiom.** Explain a rate with separate definitions for growth, elapsed time and their quotient. A reader can then inspect the unit and operands of each stage. **Avoid.** Naming everything `x`, `y` and `z` to make equations short sacrifices the author’s vocabulary. Use the symbols table for brevity.

The formula above evaluates 32 intervals because `n + 1` is arithmetic. Replacing it with `next(n)` on those 32 rows yields 31 intervals. Choose the interpretation before explaining the last row.

## Summary

| Pattern | Style review |
|---|---|
| MS-04 | Does the name survive a parameter edit? |
| MS-05 | Do names resolve independently of symbols, and do units describe the actual calculation? |
| MS-06 | Can a reader predict the final valid coordinate? |

**Related guides** · [Ordered data](03-ordered-data.md) · [Replay](06-replay-provenance.md) · [Full schema and limits](../documents.md)
