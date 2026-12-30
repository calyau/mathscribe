use mathscribe::{
    DataErrorKind, DataRequest, DataResolver, DisplaySettings, Document, DocumentError,
    DocumentEvaluation, DocumentOperand, DocumentOrigin, InputSource, OrderedData,
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{collections::HashMap, io};

const SPEC: &str = include_str!("fixtures/chapter65/calculations/harmonics.toml");
const DATA: &[u8] = include_bytes!("fixtures/chapter65/data/c2.json");
const BITS: &str = include_str!("fixtures/chapter65-numeric-bits.json");
const IDEAL: &str = include_str!("fixtures/ideal.toml");
const POP: &str = include_str!("fixtures/population.toml");
const POP_DATA: &[u8] = include_bytes!("fixtures/population.json");
const BELOW_100: std::ops::RangeInclusive<i64> = 17..=32;
const BELOW_90: std::ops::RangeInclusive<i64> = 19..=32;
const REPEATED: &[i64] = &[22, 25, 28, 30];

struct Host<'a> {
    bytes: &'a [u8],
    id: &'a str,
    version: &'a str,
    schema: &'a str,
    calls: usize,
}
impl<'a> Host<'a> {
    fn chapter(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            id: "chapter65",
            version: "1",
            schema: "c2",
            calls: 0,
        }
    }
}
impl DataResolver for Host<'_> {
    type Error = io::Error;
    fn resolve(&mut self, _: &DataRequest) -> Result<InputSource, Self::Error> {
        self.calls += 1;
        InputSource::new(self.id, self.version, self.schema, self.bytes).map_err(io::Error::other)
    }
}
fn run(spec: &str, bytes: &[u8]) -> DocumentEvaluation {
    Document::parse("chapter/calculations/harmonics.toml", spec)
        .unwrap()
        .evaluate(&mut Host::chapter(bytes), &[])
        .unwrap()
}
fn records(bytes: &[u8]) -> Vec<Value> {
    let v: Value = serde_json::from_slice(bytes).unwrap();
    v["series"].as_array().unwrap().clone()
}
fn positions(raw: &[Value]) -> HashMap<i64, usize> {
    raw.iter()
        .enumerate()
        .map(|(i, r)| (r["partial"].as_i64().unwrap(), i))
        .collect()
}
fn field<'a>(raw: &'a Value, path: &str) -> &'a Value {
    path.split('.').fold(raw, |v, k| &v[k])
}
fn verify_field(
    op: &DocumentOperand,
    raw: &[Value],
    pos: &HashMap<i64, usize>,
    anchor: i64,
    path: &str,
    run: &DocumentEvaluation,
) {
    let DocumentOrigin::Field(f) = op.origin() else {
        panic!("expected field")
    };
    let coord = anchor + i64::from(op.is_next());
    let index = pos[&coord];
    assert_eq!(f.path(), path);
    assert_eq!(f.is_next(), op.is_next());
    assert_eq!(
        (f.coordinate(), f.original_index(), f.ordered_index()),
        (coord, index, (coord - 1) as usize)
    );
    assert_eq!(f.source(), run.input().identity());
    assert_eq!(
        f.value().to_bits(),
        field(&raw[index], path).as_f64().unwrap().to_bits()
    );
}
fn verify_chapter(run: &DocumentEvaluation, bytes: &[u8], threshold: f64) {
    let raw = records(bytes);
    let pos = positions(&raw);
    assert_eq!((raw.len(), pos.len()), (33, 33));
    assert_eq!(run.input().bytes(), bytes);
    assert_eq!(
        run.input().identity().sha256(),
        format!("{:x}", Sha256::digest(bytes))
    );
    let data = OrderedData::from_json(run.input().clone(), "series", "partial", Some(1)).unwrap();
    let witnesses: Vec<(usize, String, u64)> = serde_json::from_str(BITS).unwrap();
    assert_eq!(witnesses.len(), 297);
    let mut counts = [0; 33];
    for (original, path, bits) in witnesses {
        let coord = original as i64 + 1;
        let row = &data.rows()[(coord - 1) as usize];
        assert_eq!(row.original_index(), pos[&coord]);
        assert_eq!(
            field(&raw[pos[&coord]], &path).as_f64().unwrap().to_bits(),
            bits
        );
        assert_eq!(row.number(&path).unwrap().to_bits(), bits);
        counts[(coord - 1) as usize] += 1;
    }
    assert_eq!(counts, [9; 33]);
    for (i, row) in data.rows().iter().enumerate() {
        let n = i as i64 + 1;
        assert_eq!((row.coordinate(), row.original_index()), (n, pos[&n]));
        assert_eq!(
            serde_json::from_str::<Value>(row.raw_json()).unwrap(),
            raw[pos[&n]]
        );
    }
    let col = run.column("interval").unwrap();
    assert_eq!(col.rows().len(), 32);
    assert_eq!(
        col.definition_latex(),
        r"I_{n} = 1200 \cdot \log_{2}\left(\frac{f_{n+1}}{f_{n}}\right)"
    );
    for (i, row) in col.rows().iter().enumerate() {
        let n = i as i64 + 1;
        assert_eq!(
            (row.coordinate(), row.original_index(), row.ordered_index()),
            (n, pos[&n], i)
        );
        assert_eq!(row.operands().len(), 2);
        assert!(row.operands()[0].is_next());
        assert!(!row.operands()[1].is_next());
        for op in row.operands() {
            verify_field(op, &raw, &pos, n, "frequency_hz", run);
        }
        let expected = 1200.0 * (row.operands()[0].value() / row.operands()[1].value()).log2();
        assert_eq!(row.value().to_bits(), expected.to_bits());
    }
    let domain: Vec<_> = (1..=32).collect();
    let below = run.selection("first-below").unwrap();
    let repeated = run.selection("first-repeated-key").unwrap();
    assert_eq!(below.domain(), domain);
    assert_eq!(repeated.domain(), domain);
    let expected = if threshold == 100.0 {
        BELOW_100.clone()
    } else {
        BELOW_90.clone()
    };
    assert_eq!(
        below
            .rows()
            .iter()
            .map(|r| r.coordinate())
            .collect::<Vec<_>>(),
        expected.clone().collect::<Vec<_>>()
    );
    assert_eq!(
        repeated
            .rows()
            .iter()
            .map(|r| r.coordinate())
            .collect::<Vec<_>>(),
        REPEATED
    );
    for hit in below.rows() {
        let n = hit.coordinate();
        assert_eq!(
            (hit.original_index(), hit.ordered_index()),
            (pos[&n], (n - 1) as usize)
        );
        assert_eq!(
            (hit.left().value(), hit.right().value()),
            (col.row(n).unwrap().value(), threshold)
        );
        let DocumentOrigin::Derived(row) = hit.left_operands()[0].origin() else {
            panic!("derived")
        };
        assert_eq!(row.value().to_bits(), col.row(n).unwrap().value().to_bits());
        for op in row.operands() {
            verify_field(op, &raw, &pos, n, "frequency_hz", run);
        }
        let DocumentOrigin::Parameter(p) = hit.right_operands()[0].origin() else {
            panic!("parameter")
        };
        assert_eq!((p.name(), p.value()), ("threshold", threshold));
    }
    for hit in repeated.rows() {
        assert_eq!(hit.left().value(), hit.right().value());
        for op in hit.left_operands().iter().chain(hit.right_operands()) {
            verify_field(op, &raw, &pos, hit.coordinate(), "midi.number", run);
        }
    }
    let first = repeated.first().unwrap();
    assert_eq!(first.coordinate(), 22);
    for op in first.left_operands().iter().chain(first.right_operands()) {
        let DocumentOrigin::Field(f) = op.origin() else {
            panic!("field")
        };
        assert_eq!(f.value(), 90.0);
        assert_eq!(raw[f.original_index()]["midi"]["name"], "F♯6");
    }
    let view: Vec<_> = col
        .rows()
        .iter()
        .filter(|r| (20..=24).contains(&r.coordinate()))
        .collect();
    assert_eq!(view.len(), 5);
    let DocumentOrigin::Field(next) = view[4].operands()[0].origin() else {
        panic!("field")
    };
    assert_eq!((view[4].coordinate(), next.coordinate()), (24, 25));
    assert_eq!(below.first().unwrap().coordinate(), *expected.start());
}

#[test]
fn actual_source_edit_and_replay() {
    assert_eq!(SPEC.matches("threshold = 100").count(), 1);
    let edited = SPEC.replacen("threshold = 100", "threshold = 90", 1);
    let original = run(SPEC, DATA);
    let changed = run(&edited, DATA);
    let replay = original.replay(&[("threshold", 90.0)]).unwrap();
    for (r, t, n, v, display, frequency, next) in [
        (
            &original,
            100.0,
            17,
            98.95459223036794_f64,
            "98.95",
            "1111.908652527544",
            "1177.3150438526939",
        ),
        (
            &changed,
            90.0,
            19,
            88.8006977325325,
            "88.80",
            "1242.7214351778434",
            "1308.1278265029932",
        ),
        (
            &replay,
            90.0,
            19,
            88.8006977325325,
            "88.80",
            "1242.7214351778434",
            "1308.1278265029932",
        ),
    ] {
        verify_chapter(r, DATA, t);
        let col = r.column("interval").unwrap();
        let row = col.row(n).unwrap();
        assert!((row.value() - v).abs() < 1e-9);
        let expected = format!(
            r"I_{{{n}}} = 1200 \cdot \log_{{2}}\left(\frac{{f_{{{}}}}}{{f_{{{n}}}}}\right) = 1200 \cdot \log_{{2}}\left(\frac{{{next}}}{{{frequency}}}\right) \approx {display} \,\text{{cents}}",
            n + 1
        );
        assert_eq!(row.to_latex(2).unwrap(), expected);
        for (a, b) in col
            .rows()
            .iter()
            .zip(original.column("interval").unwrap().rows())
        {
            assert_eq!(a.value().to_bits(), b.value().to_bits());
        }
        assert_eq!(
            col.definition_latex(),
            original.column("interval").unwrap().definition_latex()
        );
    }
    assert_ne!(
        original.provenance().source_sha256(),
        changed.provenance().source_sha256()
    );
    assert_eq!(
        original.provenance().source_sha256(),
        replay.provenance().source_sha256()
    );
    assert_eq!(changed.parameters(), replay.parameters());
    assert_ne!(
        changed.provenance().identity(),
        replay.provenance().identity()
    );
    assert_eq!(
        original.replay(&[]).unwrap().provenance().identity(),
        original.provenance().identity()
    );
    assert_eq!(
        replay.replay(&[]).unwrap().provenance().identity(),
        replay.provenance().identity()
    );
    let view = replay.with_display_settings(DisplaySettings::new(0).unwrap());
    assert_ne!(view.provenance().identity(), replay.provenance().identity());
    assert_eq!(
        view.column("interval")
            .unwrap()
            .row(19)
            .unwrap()
            .value()
            .to_bits(),
        replay
            .column("interval")
            .unwrap()
            .row(19)
            .unwrap()
            .value()
            .to_bits()
    );
    assert_eq!(
        original
            .selection("first-below")
            .unwrap()
            .first()
            .unwrap()
            .coordinate(),
        17
    );
}

#[test]
fn permutations_content_labels_and_failures() {
    let original = run(SPEC, DATA);
    let mut json: Value = serde_json::from_slice(DATA).unwrap();
    let rows = json["series"].as_array_mut().unwrap();
    rows.rotate_left(11);
    rows.reverse();
    let permuted = serde_json::to_vec(&json).unwrap();
    let reordered = run(SPEC, &permuted);
    verify_chapter(&reordered, &permuted, 100.0);
    assert_ne!(
        original.provenance().identity(),
        reordered.provenance().identity()
    );
    for (a, b) in original
        .column("interval")
        .unwrap()
        .rows()
        .iter()
        .zip(reordered.column("interval").unwrap().rows())
    {
        assert_eq!(
            (a.coordinate(), a.value().to_bits()),
            (b.coordinate(), b.value().to_bits())
        );
    }
    let pos = positions(&records(&permuted));
    let index = pos[&18];
    let old = json["series"][index]["frequency_hz"].as_f64().unwrap();
    json["series"][index]["frequency_hz"] = Value::from(old * 1.01);
    let changed = serde_json::to_vec(&json).unwrap();
    let revised = run(SPEC, &changed);
    let differences: Vec<_> = original
        .column("interval")
        .unwrap()
        .rows()
        .iter()
        .zip(revised.column("interval").unwrap().rows())
        .filter(|(a, b)| a.value().to_bits() != b.value().to_bits())
        .map(|(a, _)| a.coordinate())
        .collect();
    assert_eq!(differences, [17, 18]);
    for op in revised
        .column("interval")
        .unwrap()
        .row(17)
        .unwrap()
        .operands()
    {
        verify_field(op, &records(&changed), &pos, 17, "frequency_hz", &revised);
    }
    let doc = Document::parse("chapter/calculations/harmonics.toml", SPEC).unwrap();
    for host in [
        Host {
            id: "other",
            ..Host::chapter(DATA)
        },
        Host {
            version: "2",
            ..Host::chapter(DATA)
        },
        Host {
            schema: "other",
            ..Host::chapter(DATA)
        },
    ] {
        let changed = doc.evaluate(&mut { host }, &[]).unwrap();
        assert_eq!(
            changed.input().identity().sha256(),
            original.input().identity().sha256()
        );
        assert_ne!(
            changed.provenance().identity(),
            original.provenance().identity()
        );
    }
    let mut missing = records(DATA);
    missing[17].as_object_mut().unwrap().remove("frequency_hz");
    let bytes = serde_json::to_vec(&serde_json::json!({"series":missing})).unwrap();
    let err = doc.evaluate(&mut Host::chapter(&bytes), &[]).unwrap_err();
    let DocumentError::Data(err) = err else {
        panic!("data error")
    };
    assert_eq!(err.kind(), &DataErrorKind::MissingField);
    assert_eq!(
        (
            err.field(),
            err.coordinate(),
            err.original_index(),
            err.source_id()
        ),
        (Some("frequency_hz"), Some(18), Some(17), Some("chapter65"))
    );
    let invalid = SPEC.replace(
        "1200 * log2(next(frequency_hz) / frequency_hz)",
        "1 / (threshold - threshold)",
    );
    let err = Document::parse("chapter/calculations/harmonics.toml", &invalid)
        .unwrap()
        .evaluate(&mut Host::chapter(DATA), &[])
        .unwrap_err();
    assert!(matches!(err,DocumentError::Evaluation { name, coordinate:1, .. } if name=="interval"));
    assert_eq!(
        original.replay(&[]).unwrap().provenance().identity(),
        original.provenance().identity()
    );
    verify_chapter(&original, DATA, 100.0);
    verify_chapter(&reordered, &permuted, 100.0);
}

#[test]
fn generated_and_unrelated_composition() {
    let ideal = Document::parse("ideal.toml", IDEAL)
        .unwrap()
        .evaluate_generated(&[])
        .unwrap();
    let chapter = run(SPEC, DATA);
    let rows = ideal.column("interval").unwrap().rows();
    assert_eq!(rows.len(), 128);
    let mut comparisons = 0;
    for (i, row) in rows.iter().enumerate() {
        let n = i + 1;
        assert_eq!(row.coordinate(), n as i64);
        assert!((row.value() - 1200.0 * ((n + 1) as f64 / n as f64).log2()).abs() < 1e-9);
        if let Some(physical) = chapter.column("interval").unwrap().rows().get(i) {
            assert!((row.value() - physical.value()).abs() < 1e-9);
            comparisons += 1;
        }
    }
    assert_eq!(comparisons, 32);
    let pop = Document::parse("population.toml", POP)
        .unwrap()
        .evaluate(
            &mut Host {
                bytes: POP_DATA,
                id: "population",
                version: "1",
                schema: "sample",
                calls: 0,
            },
            &[],
        )
        .unwrap();
    let scaled = pop.replay(&[("scale", 2.0)]).unwrap();
    for (run, scale) in [(&pop, 1.0), (&scaled, 2.0)] {
        let rate = run.column("rate").unwrap();
        assert_eq!(rate.dependencies(), &["growth", "elapsed"]);
        assert_eq!(rate.rows().len(), 2);
        for (i, row) in rate.rows().iter().enumerate() {
            assert_eq!(
                (row.coordinate(), row.original_index()),
                [(1, 1), (2, 2)][i]
            );
            assert!((row.value() - [scale, scale * 2.0 / 3.0][i]).abs() < 1e-14);
            for op in row.operands() {
                let DocumentOrigin::Derived(parent) = op.origin() else {
                    panic!("derived")
                };
                assert_eq!(parent.coordinate(), row.coordinate());
                assert_eq!(parent.name(), op.name());
                assert_eq!(
                    parent.operands().len(),
                    if parent.name() == "growth" { 3 } else { 2 }
                );
                for leaf in parent.operands() {
                    if let DocumentOrigin::Field(f) = leaf.origin() {
                        assert_eq!(f.source(), run.input().identity());
                        assert_eq!(f.original_index(), [1, 2, 0][(f.coordinate() - 1) as usize]);
                    }
                }
            }
        }
    }
    assert_eq!(
        pop.selection("slow").unwrap().first().unwrap().coordinate(),
        2
    );
    assert!(scaled.selection("slow").unwrap().first().is_none());
    assert_ne!(pop.provenance().identity(), scaled.provenance().identity());
}
