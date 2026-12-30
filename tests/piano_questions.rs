use std::collections::HashMap;

use mathscribe::{
    Comparison as C, Expression, FieldBinding as B, InputSource, OrderedData, Predicate,
    PredicateValue as V, RowOffset, ScalarCalculation, SelectionEvaluation, SeriesCalculation,
    SeriesEvaluation,
};
use serde_json::Value;

const BYTES: &[u8] = include_bytes!("fixtures/chapter65-c2.json");
const DIGEST: &str = "b259211e8547f9c5cd3678e5cca6e6947ee66745dc82aad1cea5b5ca4d3596a5";
const BELOW_100: &[i64] = &[
    17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32,
];
const BELOW_90: &[i64] = &[19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32];
const REPEATED: &[i64] = &[22, 25, 28, 30];

struct Run {
    data: OrderedData,
    intervals: SeriesEvaluation,
    midi: SeriesEvaluation,
    below_100: SelectionEvaluation,
    below_90: SelectionEvaluation,
    repeated: SelectionEvaluation,
}

fn below(series: &SeriesEvaluation, threshold: f64) -> SelectionEvaluation {
    series
        .filter(&Predicate::new(V::Result, C::Less, V::Constant(threshold)).unwrap())
        .unwrap()
}

fn run(bytes: &[u8]) -> Run {
    let data = OrderedData::from_json(
        InputSource::new("chapter65", "1", "c2", bytes).unwrap(),
        "series",
        "partial",
        Some(1),
    )
    .unwrap();
    let calculation = |id, expr, field| {
        SeriesCalculation::new(
            ScalarCalculation::new(
                id,
                "x",
                id,
                if id == "interval" {
                    Some("cents")
                } else {
                    None
                },
                Expression::parse(expr).unwrap(),
            )
            .unwrap(),
            vec![
                B::current("a", field).unwrap(),
                B::next("b", field).unwrap(),
            ],
        )
        .unwrap()
        .evaluate(&data)
        .unwrap()
    };
    let intervals = calculation("interval", "1200 * log2(b / a)", "frequency_hz");
    let midi = calculation("midi_difference", "a - b", "midi.number");
    let below_100 = below(&intervals, 100.0);
    let below_90 = below(&intervals, 90.0);
    let repeated = midi
        .filter(&Predicate::new(V::Operand("a".into()), C::Equal, V::Operand("b".into())).unwrap())
        .unwrap();
    Run {
        data,
        intervals,
        midi,
        below_100,
        below_90,
        repeated,
    }
}

fn coords(s: &SelectionEvaluation) -> Vec<i64> {
    s.rows().iter().map(|r| r.coordinate()).collect()
}

fn verify(run: &Run, bytes: &[u8]) {
    let document: Value = serde_json::from_slice(bytes).unwrap();
    let raw = document["series"].as_array().unwrap();
    let positions: HashMap<i64, usize> = raw
        .iter()
        .enumerate()
        .map(|(i, r)| (r["partial"].as_i64().unwrap(), i))
        .collect();
    assert_eq!(
        (
            raw.len(),
            positions.len(),
            run.data.len(),
            run.intervals.len(),
            run.midi.len()
        ),
        (33, 33, 33, 32, 32)
    );
    for row in run.data.rows() {
        let n = row.coordinate();
        assert_eq!(row.original_index(), positions[&n]);
        assert_eq!(
            serde_json::from_str::<Value>(row.raw_json()).unwrap(),
            raw[positions[&n]]
        );
    }
    for (i, row) in run.intervals.rows().iter().enumerate() {
        let n = i as i64 + 1;
        assert_eq!(row.coordinate(), n);
        let ideal = 1200.0 * ((n + 1) as f64 / n as f64).log2();
        assert!((row.value() - ideal).abs() < 1e-9);
    }
    for (series, field) in [(&run.intervals, "frequency_hz"), (&run.midi, "midi.number")] {
        for (i, row) in series.rows().iter().enumerate() {
            assert_eq!(
                (row.coordinate(), row.original_index(), row.ordered_index()),
                (i as i64 + 1, positions[&(i as i64 + 1)], i)
            );
            verify_origins(row, field, &positions, raw, run.data.source());
        }
    }
    for (selection, expected, field) in [
        (&run.below_100, BELOW_100, "frequency_hz"),
        (&run.below_90, BELOW_90, "frequency_hz"),
        (&run.repeated, REPEATED, "midi.number"),
    ] {
        assert_eq!(selection.domain(), &(1..=32).collect::<Vec<_>>());
        assert_eq!(coords(selection), expected);
        assert_eq!(selection.count(), expected.len());
        for row in selection.rows() {
            verify_origins(row, field, &positions, raw, run.data.source());
        }
        let values: Vec<_> = selection.rows().iter().map(|r| r.value()).collect();
        assert_eq!(
            selection.minimum().unwrap().value(),
            values.iter().copied().fold(f64::INFINITY, f64::min)
        );
        assert_eq!(
            selection.maximum().unwrap().value(),
            values.iter().copied().fold(f64::NEG_INFINITY, f64::max)
        );
        assert!(
            (selection.mean().unwrap() - values.iter().sum::<f64>() / values.len() as f64).abs()
                < 1e-12
        );
        assert!(selection.count_latex().contains("|S|"));
        assert!(selection.mean_latex().contains(r"\sum"));
    }
    let first = run.repeated.first().unwrap();
    assert_eq!(first.coordinate(), 22);
    for origin in first.lineage() {
        assert_eq!(origin.value(), 90.0);
        assert_eq!(raw[positions[&origin.coordinate()]]["midi"]["name"], "F♯6");
    }
}

fn verify_origins(
    row: &mathscribe::SeriesRow,
    field: &str,
    positions: &HashMap<i64, usize>,
    raw: &[Value],
    source: &mathscribe::SourceIdentity,
) {
    assert_eq!(row.lineage().len(), 2);
    for (j, origin) in row.lineage().iter().enumerate() {
        let coordinate = row.coordinate() + j as i64;
        let index = positions[&coordinate];
        let value = field
            .split('.')
            .fold(&raw[index], |v, key| &v[key])
            .as_f64()
            .unwrap();
        assert_eq!(origin.alias(), ["a", "b"][j]);
        assert_eq!(origin.field(), field);
        assert_eq!(origin.offset(), [RowOffset::Current, RowOffset::Next][j]);
        assert_eq!(
            (
                origin.coordinate(),
                origin.original_index(),
                origin.ordered_index()
            ),
            (coordinate, index, (coordinate - 1) as usize)
        );
        assert_eq!(origin.source(), source);
        assert_eq!(origin.value().to_bits(), value.to_bits());
    }
}

#[test]
fn questions_threshold_and_viewport() {
    let run = run(BYTES);
    verify(&run, BYTES);
    assert_eq!(run.data.source().sha256(), DIGEST);
    let before: Vec<_> = run
        .intervals
        .rows()
        .iter()
        .map(|r| r.value().to_bits())
        .collect();
    let definition = run.intervals.definition_latex().to_owned();
    for (selection, anchor, value, display) in [
        (&run.below_100, 17, 98.95459223036794, "98.95"),
        (&run.below_90, 19, 88.8006977325325, "88.80"),
    ] {
        let row = selection.first().unwrap();
        assert_eq!(row.coordinate(), anchor);
        assert_eq!(
            (row.lineage()[0].coordinate(), row.lineage()[1].coordinate()),
            (anchor, anchor + 1)
        );
        assert!((row.value() - value).abs() < 1e-9);
        assert!(
            row.to_latex(2)
                .unwrap()
                .ends_with(&format!(r"\approx {display} \,\text{{cents}}"))
        );
    }
    let viewport: Vec<_> = run
        .intervals
        .rows()
        .iter()
        .filter(|r| (20..=24).contains(&r.coordinate()))
        .collect();
    assert_eq!(viewport.len(), 5);
    assert_eq!(viewport[4].lineage()[1].coordinate(), 25);
    assert_eq!(run.below_100.first().unwrap().coordinate(), 17);
    assert_eq!(run.below_90.first().unwrap().coordinate(), 19);
    let boundary = below(&run.intervals, run.intervals.rows()[16].value());
    assert_eq!(boundary.first().unwrap().coordinate(), 18);
    let raw = below(&run.intervals, 98.953);
    assert_eq!(raw.first().unwrap().coordinate(), 18);
    let rounded_first = run
        .intervals
        .rows()
        .iter()
        .find(|r| format!("{:.2}", r.value()).parse::<f64>().unwrap() < 98.953)
        .unwrap();
    assert_eq!(rounded_first.coordinate(), 17);
    assert_eq!(run.intervals.definition_latex(), definition);
    assert_eq!(
        run.intervals
            .rows()
            .iter()
            .map(|r| r.value().to_bits())
            .collect::<Vec<_>>(),
        before
    );
    assert_eq!(coords(&run.repeated), REPEATED);
}

#[test]
fn full_permutation_preserves_values_and_rebinds_origins() {
    let original = run(BYTES);
    let original_bits: Vec<_> = original
        .below_100
        .rows()
        .iter()
        .map(|r| (r.coordinate(), r.value().to_bits()))
        .collect();
    let mut doc: Value = serde_json::from_slice(BYTES).unwrap();
    let rows = doc["series"].as_array_mut().unwrap();
    rows.rotate_left(11);
    rows.reverse();
    let bytes = serde_json::to_vec(&doc).unwrap();
    let permuted = run(&bytes);
    verify(&permuted, &bytes);
    assert_ne!(
        original.data.source().sha256(),
        permuted.data.source().sha256()
    );
    for (a, b) in [
        (&original.intervals, &permuted.intervals),
        (&original.midi, &permuted.midi),
    ] {
        assert_eq!(a.definition_latex(), b.definition_latex());
        for (x, y) in a.rows().iter().zip(b.rows()) {
            assert_eq!(
                (x.coordinate(), x.value().to_bits()),
                (y.coordinate(), y.value().to_bits())
            );
        }
    }
    for (a, b) in [
        (&original.below_100, &permuted.below_100),
        (&original.below_90, &permuted.below_90),
        (&original.repeated, &permuted.repeated),
    ] {
        assert_eq!(coords(a), coords(b));
        for (x, y) in a.rows().iter().zip(b.rows()) {
            assert_eq!(x.value().to_bits(), y.value().to_bits());
            for (u, v) in x.lineage().iter().zip(y.lineage()) {
                assert_eq!(
                    (u.coordinate(), u.value().to_bits()),
                    (v.coordinate(), v.value().to_bits())
                );
                assert_ne!(u.source().sha256(), v.source().sha256());
            }
        }
    }
    assert_eq!(original.below_100.source().sha256(), DIGEST);
    assert_eq!(
        original
            .below_100
            .rows()
            .iter()
            .map(|r| (r.coordinate(), r.value().to_bits()))
            .collect::<Vec<_>>(),
        original_bits
    );
}
