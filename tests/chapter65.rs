use std::collections::HashMap;

use mathscribe::{
    DataErrorKind, Error, Expression, FieldBinding, InputSource, OrderedData, RowOffset,
    ScalarCalculation, SeriesCalculation, SeriesEvaluation,
};
use serde_json::Value;
use sha2::{Digest, Sha256};

const BYTES: &[u8] = include_bytes!("fixtures/chapter65-c2.json");
const BITS: &str = include_str!("fixtures/chapter65-numeric-bits.json");
const DIGEST: &str = "b259211e8547f9c5cd3678e5cca6e6947ee66745dc82aad1cea5b5ca4d3596a5";

fn calculations() -> (SeriesCalculation, SeriesCalculation) {
    let scalar = |id, symbol, unit, expression| {
        ScalarCalculation::new(
            id,
            symbol,
            id,
            Some(unit),
            Expression::parse(expression).unwrap(),
        )
        .unwrap()
    };
    (
        SeriesCalculation::new(
            scalar("frequency", "f", "Hz", "a"),
            vec![FieldBinding::current("a", "frequency_hz").unwrap()],
        )
        .unwrap(),
        SeriesCalculation::new(
            scalar("interval", "c", "cents", "1200 * log2(b / a)"),
            vec![
                FieldBinding::current("a", "frequency_hz").unwrap(),
                FieldBinding::next("b", "frequency_hz").unwrap(),
            ],
        )
        .unwrap(),
    )
}

fn load(bytes: &[u8], version: &str) -> OrderedData {
    OrderedData::from_json(
        InputSource::new("chapter65", version, "c2", bytes).unwrap(),
        "series",
        "partial",
        Some(1),
    )
    .unwrap()
}

fn raw(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes).unwrap()
}
fn coordinate(row: &Value) -> i64 {
    row["partial"].as_i64().unwrap()
}
fn position_map(rows: &[Value]) -> HashMap<i64, usize> {
    let positions: HashMap<_, _> = rows
        .iter()
        .enumerate()
        .map(|(i, row)| (coordinate(row), i))
        .collect();
    assert_eq!(positions.len(), rows.len());
    positions
}
fn field<'a>(row: &'a Value, path: &str) -> &'a Value {
    path.split('.').fold(row, |v, part| &v[part])
}
fn bits(value: &Value) -> u64 {
    value.as_f64().unwrap().to_bits()
}

fn verify(data: &OrderedData, current: &SeriesEvaluation, pairs: &SeriesEvaluation, bytes: &[u8]) {
    let document = raw(bytes);
    let rows = document["series"].as_array().unwrap();
    let positions = position_map(rows);
    let digest = format!("{:x}", Sha256::digest(bytes));
    assert_eq!(
        (rows.len(), data.len(), current.len(), pairs.len()),
        (33, 33, 33, 32)
    );
    assert_eq!(data.source().sha256(), digest);
    for result in [current, pairs] {
        assert_eq!(result.source(), data.source());
        assert_eq!(result.input_len(), 33);
    }
    for (i, row) in data.rows().iter().enumerate() {
        let n = (i + 1) as i64;
        let index = positions[&n];
        let expected = &rows[index];
        assert_eq!((row.coordinate(), row.original_index()), (n, index));
        assert_eq!(raw(row.raw_json().as_bytes()), *expected);
        let result = &current.rows()[i];
        assert_eq!(
            (
                result.coordinate(),
                result.original_index(),
                result.ordered_index()
            ),
            (n, index, i)
        );
        assert_eq!(result.value().to_bits(), bits(&expected["frequency_hz"]));
        assert_eq!(result.lineage().len(), 1);
        let origin = &result.lineage()[0];
        assert_eq!(
            (origin.alias(), origin.field(), origin.offset()),
            ("a", "frequency_hz", RowOffset::Current)
        );
        assert_eq!(
            (
                origin.coordinate(),
                origin.original_index(),
                origin.ordered_index()
            ),
            (n, index, i)
        );
        assert_eq!(origin.source(), data.source());
        assert_eq!(origin.value().to_bits(), bits(&expected["frequency_hz"]));
    }
    for (i, row) in pairs.rows().iter().enumerate() {
        let n = i + 1;
        assert_eq!(
            (row.coordinate(), row.original_index(), row.ordered_index()),
            (n as i64, positions[&(n as i64)], i)
        );
        assert_eq!(row.lineage().len(), 2);
        for (j, origin) in row.lineage().iter().enumerate() {
            let coord = (n + j) as i64;
            let index = positions[&coord];
            assert_eq!(origin.alias(), ["a", "b"][j]);
            assert_eq!(origin.field(), "frequency_hz");
            assert_eq!(origin.offset(), [RowOffset::Current, RowOffset::Next][j]);
            assert_eq!(
                (
                    origin.coordinate(),
                    origin.original_index(),
                    origin.ordered_index()
                ),
                (coord, index, i + j)
            );
            assert_eq!(origin.source(), data.source());
            assert_eq!(origin.value().to_bits(), bits(&rows[index]["frequency_hz"]));
        }
    }
}

fn run(
    data: &OrderedData,
    calculations: &(SeriesCalculation, SeriesCalculation),
) -> (SeriesEvaluation, SeriesEvaluation) {
    (
        calculations.0.evaluate(data).unwrap(),
        calculations.1.evaluate(data).unwrap(),
    )
}

fn verify_original_bits(data: &OrderedData) {
    let witnesses: Vec<(usize, String, u64)> = serde_json::from_str(BITS).unwrap();
    assert_eq!(witnesses.len(), 297);
    let mut counts = [0; 33];
    for (original_index, path, expected) in witnesses {
        // The static witness's original coordinate is independent of the new array order.
        let row = &data.rows()[original_index];
        assert_eq!(row.coordinate(), (original_index + 1) as i64);
        assert_eq!(row.number(&path).unwrap().to_bits(), expected);
        counts[original_index] += 1;
    }
    assert_eq!(counts, [9; 33]);
}

fn snapshot(series: &SeriesEvaluation) -> String {
    let mut out = format!(
        "{:?}|{}|{}|{}",
        series.source(),
        series.symbolic_latex(),
        series.definition_latex(),
        series.expression_source()
    );
    for row in series.rows() {
        out.push_str(&format!(
            "|{}:{}:{}:{}:{}",
            row.coordinate(),
            row.original_index(),
            row.ordered_index(),
            row.value().to_bits(),
            row.to_latex(2).unwrap()
        ));
        for origin in row.lineage() {
            out.push_str(&format!(
                "|{}:{}:{:?}:{}:{}:{}:{}:{:?}",
                origin.alias(),
                origin.field(),
                origin.offset(),
                origin.coordinate(),
                origin.original_index(),
                origin.ordered_index(),
                origin.value().to_bits(),
                origin.source()
            ));
        }
    }
    out
}

#[test]
fn complete_fixture_and_bits() {
    let data = load(BYTES, "1");
    let (current, pairs) = run(&data, &calculations());
    verify(&data, &current, &pairs, BYTES);
    assert_eq!(data.source().sha256(), DIGEST);
    let document = raw(BYTES);
    let witnesses: Vec<(usize, String, u64)> = serde_json::from_str(BITS).unwrap();
    assert_eq!(witnesses.len(), 297);
    let mut counts = [0; 33];
    for (i, path, expected) in witnesses {
        let row = &data.rows()[i];
        assert_eq!(row.original_index(), i);
        assert_eq!(bits(field(&document["series"][i], &path)), expected);
        assert_eq!(row.number(&path).unwrap().to_bits(), expected);
        counts[i] += 1;
    }
    assert_eq!(counts, [9; 33]);
    for (i, row) in pairs.rows().iter().enumerate() {
        let n = i + 1;
        let expected = 1200.0 * (((n + 1) as f64) / (n as f64)).log2();
        assert!((row.value() - expected).abs() < 1e-9, "n={n}");
    }
    assert_eq!(current.rows()[32].coordinate(), 33);
    let row = &pairs.rows()[16];
    assert!((row.value() - 98.95459223036794).abs() < 1e-9);
    assert_eq!(
        (row.lineage()[0].coordinate(), row.lineage()[1].coordinate()),
        (17, 18)
    );
    assert_eq!(row.evaluation().evaluation().source(), "1200 * log2(b / a)");
    assert_eq!(
        row.evaluation().evaluation().symbolic_latex(),
        r"1200 \cdot \log_{2}\left(\frac{b}{a}\right)"
    );
    assert_eq!(
        row.symbolic_latex(),
        r"1200 \cdot \log_{2}\left(\frac{\text{frequency\_hz}_{n+1}}{\text{frequency\_hz}_{n}}\right)"
    );
    let first = document["series"][16]["frequency_hz"].as_f64().unwrap();
    let next = document["series"][17]["frequency_hz"].as_f64().unwrap();
    assert_eq!(
        row.evaluation().evaluation().substituted_latex(),
        format!(r"1200 \cdot \log_{{2}}\left(\frac{{{next}}}{{{first}}}\right)")
    );
    assert_eq!(
        row.definition_latex(),
        format!("c = {}", row.symbolic_latex())
    );
    assert_eq!(
        row.to_latex(2).unwrap(),
        format!(
            "{} = {} \\approx 98.95 \\,\\text{{cents}}",
            row.definition_latex(),
            row.evaluation().evaluation().substituted_latex()
        )
    );
    assert_eq!(pairs.software_version(), env!("CARGO_PKG_VERSION"));
}

#[test]
fn full_permutation_and_single_frequency_revision() {
    let (old_current, old_pairs, old_snapshots) = {
        let calculations = calculations();
        let original = load(BYTES, "1");
        let (current, pairs) = run(&original, &calculations);
        let before = (snapshot(&current), snapshot(&pairs));
        let document = raw(BYTES);
        let mut permuted = document.clone();
        let array = permuted["series"].as_array_mut().unwrap();
        array.rotate_left(11);
        array.reverse();
        let positions = position_map(array);
        assert_eq!(positions.len(), 33);
        let bytes = serde_json::to_vec(&permuted).unwrap();
        let reordered = load(&bytes, "1");
        assert_ne!(original.source().sha256(), reordered.source().sha256());
        let (pc, pp) = run(&reordered, &calculations);
        verify(&reordered, &pc, &pp, &bytes);
        verify_original_bits(&reordered);
        for row in reordered.rows() {
            let old_index = position_map(document["series"].as_array().unwrap())[&row.coordinate()];
            assert_eq!(
                raw(row.raw_json().as_bytes()),
                document["series"][old_index]
            );
        }
        for (a, b) in current.rows().iter().zip(pc.rows()) {
            assert_eq!(
                (a.coordinate(), a.value().to_bits()),
                (b.coordinate(), b.value().to_bits())
            );
            assert_eq!(b.original_index(), positions[&b.coordinate()]);
        }
        for (a, b) in pairs.rows().iter().zip(pp.rows()) {
            assert_eq!(
                (a.coordinate(), a.value().to_bits()),
                (b.coordinate(), b.value().to_bits())
            );
            for origin in b.lineage() {
                assert_eq!(origin.original_index(), positions[&origin.coordinate()]);
            }
        }
        let mut changed = document.clone();
        let index = position_map(document["series"].as_array().unwrap())[&18];
        let old_frequency = changed["series"][index]["frequency_hz"].as_f64().unwrap();
        changed["series"][index]["frequency_hz"] = Value::from(old_frequency * 1.01);
        let mut restored = changed.clone();
        restored["series"][index]["frequency_hz"] =
            document["series"][index]["frequency_hz"].clone();
        assert_eq!(restored, document);
        let bytes = serde_json::to_vec(&changed).unwrap();
        let revised = load(&bytes, "1");
        let (rc, rp) = run(&revised, &calculations);
        verify(&revised, &rc, &rp, &bytes);
        assert_ne!(original.source().sha256(), revised.source().sha256());
        let changed_current: Vec<_> = current
            .rows()
            .iter()
            .zip(rc.rows())
            .filter(|(a, b)| a.value().to_bits() != b.value().to_bits())
            .map(|(a, _)| a.coordinate())
            .collect();
        let changed_pairs: Vec<_> = pairs
            .rows()
            .iter()
            .zip(rp.rows())
            .filter(|(a, b)| a.value().to_bits() != b.value().to_bits())
            .map(|(a, _)| a.coordinate())
            .collect();
        assert_eq!(changed_current, [18]);
        assert_eq!(changed_pairs, [17, 18]);
        let freq = |n| {
            changed["series"][position_map(changed["series"].as_array().unwrap())[&n]]["frequency_hz"].as_f64().unwrap()
        };
        for n in [17, 18] {
            let ideal = 1200.0 * (freq(n + 1) / freq(n)).log2();
            assert!((rp.rows()[n as usize - 1].value() - ideal).abs() < 1e-9);
        }
        assert_eq!((snapshot(&current), snapshot(&pairs)), before);
        (current, pairs, before)
    };
    assert_eq!(
        (snapshot(&old_current), snapshot(&old_pairs)),
        old_snapshots
    );
    assert_eq!(old_pairs.source().sha256(), DIGEST);
}

#[test]
fn identity_changes_and_failed_runs_preserve_snapshots() {
    let calculations = calculations();
    let source = InputSource::new("chapter65", "1", "c2", BYTES).unwrap();
    let data = OrderedData::from_json(source.clone(), "series", "partial", Some(1)).unwrap();
    let (current, pairs) = run(&data, &calculations);
    let before = (snapshot(&current), snapshot(&pairs));
    let version = load(BYTES, "2");
    let mut spaced = BYTES.to_vec();
    spaced.push(b'\n');
    let whitespace = load(&spaced, "1");
    assert_eq!(version.source().sha256(), data.source().sha256());
    assert_ne!(version.source(), data.source());
    assert_ne!(whitespace.source().sha256(), data.source().sha256());
    for revised in [&version, &whitespace] {
        let (c, p) = run(revised, &calculations);
        for (old, new) in [(&current, &c), (&pairs, &p)] {
            for (a, b) in old.rows().iter().zip(new.rows()) {
                assert_eq!(
                    (a.coordinate(), a.original_index(), a.value().to_bits()),
                    (b.coordinate(), b.original_index(), b.value().to_bits())
                );
                for (x, y) in a.lineage().iter().zip(b.lineage()) {
                    assert_eq!(
                        (
                            x.coordinate(),
                            x.original_index(),
                            x.ordered_index(),
                            x.value().to_bits()
                        ),
                        (
                            y.coordinate(),
                            y.original_index(),
                            y.ordered_index(),
                            y.value().to_bits()
                        )
                    );
                    assert_eq!(y.source(), revised.source());
                }
            }
        }
    }
    assert_eq!(source.bytes(), BYTES);
    let mut missing = raw(BYTES);
    let positions = position_map(missing["series"].as_array().unwrap());
    missing["series"][positions[&33]]
        .as_object_mut()
        .unwrap()
        .remove("frequency_hz");
    let e = calculations
        .1
        .evaluate(&load(&serde_json::to_vec(&missing).unwrap(), "1"))
        .unwrap_err();
    assert_eq!(e.kind(), &DataErrorKind::MissingField);
    assert_eq!(
        (e.field(), e.coordinate(), e.original_index(), e.source_id()),
        (
            Some("frequency_hz"),
            Some(33),
            Some(positions[&33]),
            Some("chapter65")
        )
    );
    let mut invalid = raw(BYTES);
    invalid["series"][positions[&18]]["frequency_hz"] = Value::from(-1.0);
    let e = calculations
        .1
        .evaluate(&load(&serde_json::to_vec(&invalid).unwrap(), "1"))
        .unwrap_err();
    assert!(
        matches!(e.kind(), DataErrorKind::Evaluation { calculation_id, error: Error::LogDomain } if calculation_id == "interval")
    );
    assert_eq!(
        (e.coordinate(), e.original_index(), e.source_id()),
        (Some(17), Some(positions[&17]), Some("chapter65"))
    );
    assert_eq!((snapshot(&current), snapshot(&pairs)), before);
}
