# 04 · Select the rows you mean to summarise

A sensor reports 6, 2, 6 and 9. How many readings exceed 4? What is their mean, and where did the smallest qualifying value first occur? An equal value in a different row is another measurement.

## MS-10 · SHOULD · Filter once, then reduce the selected population

Use this [Rust consumer](01-first-calculation.md) when you need the reductions on `SelectionEvaluation`. A TOML `[select.name]` gives document matches. Schema 1 has no `mean(...)` expression.

```rust
use mathscribe::{
    Comparison, Expression, FieldBinding, InputSource, OrderedData, Predicate,
    PredicateValue, ScalarCalculation, SeriesCalculation,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let json = br#"[{"t":1,"v":6},{"t":2,"v":2},{"t":3,"v":6},{"t":4,"v":9}]"#;
    let input = InputSource::new("sensor", "1", "reading", json)?;
    let data = OrderedData::from_json(input, "", "t", Some(1))?;
    let scalar =
        ScalarCalculation::new("reading", "r", "Signal", None, Expression::parse("a")?)?;
    let rule = SeriesCalculation::new(scalar, vec![FieldBinding::current("a", "v")?])?;
    let series = rule.evaluate(&data)?;
    let above = |limit| {
        Predicate::new(
            PredicateValue::Result,
            Comparison::Greater,
            PredicateValue::Constant(limit),
        )
    };
    let selected = series.filter(&above(4.0)?)?;
    assert_eq!(selected.domain(), &[1, 2, 3, 4]);
    assert_eq!(selected.count(), 3);
    assert_eq!(selected.minimum().map(|row| row.coordinate()), Some(1));
    assert_eq!(selected.maximum().map(|row| row.coordinate()), Some(4));
    assert_eq!(selected.mean(), Some(7.0));
    println!("{}", selected.mean_latex());

    let empty = series.filter(&above(9.0)?)?;
    assert_eq!(empty.count(), 0);
    assert!(empty.first().is_none() && empty.mean().is_none());
    Ok(())
}
```

**Idiom.** Reduce 6, 6 and 9. Their mean is 7. **Avoid.** Collecting distinct values first gives (6 + 9) / 2 = 7.5 and loses the observation at coordinate 3. The library mean rounds the exact sum divided by the count once to binary64.

## MS-11 · MUST · Separate the test from the quantity being reduced

`PredicateValue::Result` tests the calculated value. `PredicateValue::Operand("a".into())` tests the original binding. In the program the two happen to agree.

**Counterexample.** Change the scalar to `2 * a` and ask for values above 8. Testing results selects 12, 12 and 18. Testing operand `a` selects only the row whose result is 18. Both means are means of **results**. Choose the predicate to match the question.

`first()` returns the earliest selected coordinate. `minimum()` returns the row with the least selected value and breaks ties by earliest coordinate. A descending sequence exposes the difference.

## MS-12 · AVOID · Inventing a value for absence

**Idiom.** Match `Some(value)` and `None` separately. Report “no readings above 9” for this empty set. **Avoid.** `empty.mean().unwrap_or(0.0)` falsely reports a measured zero. A zero count is meaningful. An empty mean or extremum is absent. The comparison is strict, so the reading equal to 9 is excluded.

## Summary

| Pattern | Preserve |
|---|---|
| MS-10 | Original multiplicity and the whole candidate domain |
| MS-11 | The distinction between the tested quantity and reduced result |
| MS-12 | The distinction between zero, no match and an evaluation error |

**Related guides** · [Ordered input](03-ordered-data.md) · [Worked investigation](08-worked-investigation.md) · [Selection example](../../examples/selection.rs)
