use mathscribe::{
    DataRequest, DataResolver, DisplaySettings, Document, DocumentError, DocumentOrigin, InputKind,
    InputSource, ProvenanceNodeKind,
};
use std::io;

const IDEAL: &str = include_str!("fixtures/ideal.toml");
const POP: &str = include_str!("fixtures/population.toml");
const POP_DATA: &[u8] = include_bytes!("fixtures/population.json");
const CHAPTER: &str = include_str!("fixtures/chapter65/calculations/harmonics.toml");
const CHAPTER_DATA: &[u8] = include_bytes!("fixtures/chapter65/data/c2.json");

struct Host<'a> {
    bytes: &'a [u8],
    id: &'a str,
    version: &'a str,
    schema: &'a str,
    calls: usize,
}
impl DataResolver for Host<'_> {
    type Error = io::Error;
    fn resolve(&mut self, _: &DataRequest) -> Result<InputSource, Self::Error> {
        self.calls += 1;
        InputSource::new(self.id, self.version, self.schema, self.bytes).map_err(io::Error::other)
    }
}
fn host(bytes: &[u8]) -> Host<'_> {
    Host {
        bytes,
        id: "host",
        version: "v1",
        schema: "json",
        calls: 0,
    }
}
fn domain(start: i64, end: i64, step: i64) -> String {
    format!(
        "schema = 1\nid = 'range'\n[domain]\nvariable = 'n'\nstart = {start}\nend = {end}\nstep = {step}\n[symbols]\nn = 'n'\n[derive.copy]\nexpression = 'n'\ndescription = 'Coordinate'\n"
    )
}
#[test]
fn domain_bounds_and_schema() {
    for (start, end, step, expected) in [
        (2, 9, 3, vec![2, 5, 8]),
        (4, 4, 1, vec![4]),
        (-3, 1, 2, vec![-3, -1, 1]),
        (
            -9_007_199_254_740_991,
            -9_007_199_254_740_989,
            1,
            vec![
                -9_007_199_254_740_991,
                -9_007_199_254_740_990,
                -9_007_199_254_740_989,
            ],
        ),
        (
            9_007_199_254_740_990,
            9_007_199_254_740_991,
            1,
            vec![9_007_199_254_740_990, 9_007_199_254_740_991],
        ),
    ] {
        let doc = Document::parse("range", &domain(start, end, step)).unwrap();
        assert!(doc.data_request().is_none());
        let mut resolver = host(b"invalid");
        let run = doc.evaluate(&mut resolver, &[]).unwrap();
        assert_eq!(resolver.calls, 0);
        assert_eq!(
            run.column("copy")
                .unwrap()
                .rows()
                .iter()
                .map(|r| r.coordinate())
                .collect::<Vec<_>>(),
            expected
        );
        assert_eq!(doc.generated_domain().unwrap().count(), expected.len());
    }
    assert!(Document::parse("range", &domain(1, 4096, 1)).is_ok());
    for (a, b, c) in [
        (1, 4097, 1),
        (3, 2, 1),
        (1, 3, 0),
        (1, 3, -1),
        (-9_007_199_254_740_991, 9_007_199_254_740_991, 1),
        (0, 9_007_199_254_740_992, 1),
        (0, 1, 9_007_199_254_740_992),
    ] {
        assert!(
            Document::parse("range", &domain(a, b, c)).is_err(),
            "{a} {b} {c}"
        );
    }
    let valid = domain(1, 3, 1);
    for bad in [
        valid.replace("start = 1", "start = 1.0"),
        valid.replace("step = 1", "step = '1'"),
        valid.replace("step = 1", "step = 1\nextra = 1"),
        valid.replace("variable = 'n'", "variable = 'next'"),
        valid.replace("variable = 'n'", "variable = 'copy'"),
        valid.replace("variable = 'n'", "variable = 'a.b'"),
        valid.replace(
            "[domain]",
            "[data]\nsource = 'x'\nrecords = ''\norder-by = 'n'\n[domain]",
        ),
        "schema = 1\nid = 'none'".into(),
    ] {
        assert!(Document::parse("range", &bad).is_err(), "{bad}");
    }
}
#[test]
fn ideal_all_rows_and_narrowing() {
    let run = Document::parse("ideal", IDEAL)
        .unwrap()
        .evaluate_generated(&[])
        .unwrap();
    let chapter = Document::parse("chapter", CHAPTER)
        .unwrap()
        .evaluate(&mut host(CHAPTER_DATA), &[])
        .unwrap();
    let ideal = run.column("interval").unwrap();
    assert_eq!(ideal.rows().len(), 128);
    assert_eq!(
        ideal.definition_latex(),
        r"I_{n} = 1200 \cdot \log_{2}\left(\frac{\left(n + 1\right)}{n}\right)"
    );
    assert!(
        ideal
            .row(17)
            .unwrap()
            .worked_symbolic_latex()
            .contains(r"\left(17 + 1\right)")
    );
    for (i, row) in ideal.rows().iter().enumerate() {
        let n = i + 1;
        assert_eq!(row.coordinate(), n as i64);
        let expected = 1200.0 * ((n + 1) as f64 / n as f64).log2();
        println!(
            "n={} actual={} ideal={} error={}",
            n,
            row.value(),
            expected,
            (row.value() - expected).abs()
        );
        assert!((row.value() - expected).abs() < 1e-9);
        if n <= 32 {
            let actual = chapter
                .column("interval")
                .unwrap()
                .row(n as i64)
                .unwrap()
                .value();
            println!(
                "n={} chapter={} error={}",
                n,
                actual,
                (row.value() - actual).abs()
            );
            assert!((row.value() - actual).abs() < 1e-9);
        }
    }
    let text = domain(1, 5, 1)
        + "[derive.delta]\nexpression = 'next(n) - n'\ndescription = 'delta'\n[derive.later]\nexpression = 'next(delta)'\ndescription = 'later'\n";
    let narrowed = Document::parse("range", &text)
        .unwrap()
        .evaluate_generated(&[])
        .unwrap();
    assert_eq!(narrowed.column("delta").unwrap().rows().len(), 4);
    let later = narrowed.column("later").unwrap();
    assert_eq!(later.rows().len(), 3);
    let DocumentOrigin::Derived(parent) = later.row(1).unwrap().operands()[0].origin() else {
        panic!("derived")
    };
    assert_eq!((parent.coordinate(), parent.value()), (2, 1.0));
    let negative =
        domain(-3, -2, 1) + "[derive.diff]\nexpression = 'n - n'\ndescription = 'difference'\n";
    let run = Document::parse("range", &negative)
        .unwrap()
        .evaluate_generated(&[])
        .unwrap();
    assert_eq!(
        run.column("diff")
            .unwrap()
            .row(-3)
            .unwrap()
            .worked_symbolic_latex(),
        r"\left(-3\right) - \left(-3\right)"
    );
}
#[test]
fn pinned_replay_and_provenance() {
    let doc = Document::parse("chapter", CHAPTER).unwrap();
    let run = {
        let mut h = host(CHAPTER_DATA);
        let r = doc.evaluate(&mut h, &[("threshold", 90.0)]).unwrap();
        assert_eq!(h.calls, 1);
        r
    };
    let p = run.provenance();
    assert_eq!(p.schema(), 1);
    assert_eq!(p.document_id(), doc.id());
    assert_eq!(p.location(), std::path::Path::new("chapter"));
    assert_eq!(p.input(), run.input().identity());
    assert_eq!(p.input_kind(), &InputKind::External);
    assert_eq!(
        p.software(),
        concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION"))
    );
    assert!(p.nodes().iter().any(|n| n.name() == "first-below"
        && n.kind() == ProvenanceNodeKind::Selection
        && n.dependencies() == ["interval"]));
    let replay = run.replay(&[]).unwrap();
    assert_eq!(replay.provenance().identity(), p.identity());
    assert_eq!(
        replay
            .selection("first-below")
            .unwrap()
            .first()
            .unwrap()
            .coordinate(),
        19
    );
    let again = replay.replay(&[("threshold", 100.0)]).unwrap();
    assert_eq!(
        again
            .selection("first-below")
            .unwrap()
            .first()
            .unwrap()
            .coordinate(),
        17
    );
    assert_eq!(
        run.selection("first-below")
            .unwrap()
            .first()
            .unwrap()
            .coordinate(),
        19
    );
    for overrides in [
        vec![("bad", 1.0)],
        vec![("threshold", f64::NAN)],
        vec![("threshold", 1.0), ("threshold", 2.0)],
    ] {
        assert!(matches!(
            run.replay(&overrides),
            Err(DocumentError::Override(_))
        ));
    }
    assert!(doc.evaluate_generated(&[]).is_err());
    let partial = Document::parse("pop", POP)
        .unwrap()
        .evaluate(&mut host(POP_DATA), &[("scale", 3.0), ("threshold", 2.5)])
        .unwrap();
    let partial = partial.replay(&[("threshold", 1.0)]).unwrap();
    assert_eq!(
        partial.parameters(),
        &[("scale".into(), 3.0), ("threshold".into(), 1.0)]
    );
    let base = Document::parse("pop", POP)
        .unwrap()
        .evaluate(&mut host(POP_DATA), &[])
        .unwrap();
    let id = base.provenance().identity();
    for h in [
        Host {id:"other",..host(POP_DATA)}, Host {version:"v2",..host(POP_DATA)},
        Host {schema:"other",..host(POP_DATA)}, host(b"[{\"sample\":1,\"day\":0,\"count\":10},{\"sample\":2,\"day\":1,\"count\":20},{\"sample\":3,\"day\":4,\"count\":81}]"),
    ] {
        let changed = Document::parse("pop",POP).unwrap().evaluate(&mut {h}, &[]).unwrap();
        assert_ne!(changed.provenance().identity(),id);
        assert_eq!(base.replay(&[]).unwrap().provenance().identity(),id);
    }
    let edited = POP.replace("threshold = 0.75", "threshold = 1.5");
    let text = Document::parse("pop", &edited)
        .unwrap()
        .evaluate(&mut host(POP_DATA), &[])
        .unwrap();
    let override_run = base.replay(&[("threshold", 1.5)]).unwrap();
    assert_eq!(text.parameters(), override_run.parameters());
    assert_ne!(
        text.provenance().identity(),
        override_run.provenance().identity()
    );
    let plus = base.replay(&[("threshold", 0.0)]).unwrap();
    let minus = base.replay(&[("threshold", -0.0)]).unwrap();
    assert_ne!(plus.provenance().identity(), minus.provenance().identity());
    assert_eq!(
        minus.replay(&[]).unwrap().parameters()[1].1.to_bits(),
        (-0.0f64).to_bits()
    );
    let moved = Document::parse("elsewhere", POP)
        .unwrap()
        .evaluate(&mut host(POP_DATA), &[])
        .unwrap();
    assert_ne!(moved.provenance().identity(), id);
}
#[test]
fn display_is_view_metadata() {
    assert!(DisplaySettings::new(16).is_err());
    let run = Document::parse("chapter", CHAPTER)
        .unwrap()
        .evaluate(&mut host(CHAPTER_DATA), &[("threshold", 90.0)])
        .unwrap();
    let zero = run.with_display_settings(DisplaySettings::new(0).unwrap());
    assert_ne!(run.provenance().identity(), zero.provenance().identity());
    assert!(
        run.worked_latex("interval", 19)
            .unwrap()
            .unwrap()
            .contains("88.80")
    );
    assert!(
        zero.worked_latex("interval", 19)
            .unwrap()
            .unwrap()
            .contains("89")
    );
    assert!(zero.worked_latex("absent", 19).unwrap().is_none());
    assert!(zero.worked_latex("interval", 99).unwrap().is_none());
    assert_eq!(
        run.column("interval").unwrap().definition_latex(),
        zero.column("interval").unwrap().definition_latex()
    );
    for (a, b) in run
        .column("interval")
        .unwrap()
        .rows()
        .iter()
        .zip(zero.column("interval").unwrap().rows())
    {
        assert_eq!(a.value().to_bits(), b.value().to_bits());
    }
    assert_eq!(
        run.selection("first-below").unwrap().domain(),
        zero.selection("first-below").unwrap().domain()
    );
    assert_eq!(run.provenance().input(), zero.provenance().input());
    assert_eq!(
        zero.replay(&[]).unwrap().provenance().identity(),
        zero.provenance().identity()
    );
    assert_eq!(
        zero.replay(&[("threshold", 100.0)])
            .unwrap()
            .provenance()
            .display()
            .decimal_places(),
        0
    );
}
#[test]
fn population_values_and_positions() {
    let doc = Document::parse("population", POP).unwrap();
    let run = doc.evaluate(&mut host(POP_DATA), &[]).unwrap();
    let rate = run.column("rate").unwrap();
    assert_eq!(rate.dependencies(), &["growth", "elapsed"]);
    for (r, (coordinate, original, value)) in
        rate.rows().iter().zip([(1, 1, 1.0), (2, 2, 2.0 / 3.0)])
    {
        assert_eq!((r.coordinate(), r.original_index()), (coordinate, original));
        assert!((r.value() - value).abs() < 1e-14);
    }
    assert_eq!(
        run.selection("slow").unwrap().first().unwrap().coordinate(),
        2
    );
    let changed = run.replay(&[("scale", 2.0)]).unwrap();
    assert!(changed.selection("slow").unwrap().first().is_none());
    assert_eq!(run.column("rate").unwrap().row(1).unwrap().value(), 1.0);
}

#[test]
fn failed_arithmetic_replay_preserves_snapshot() {
    let spec = domain(1, 3, 1).replace("[symbols]", "[parameters]\ngain = 2\n[symbols]")
        + "[derive.inverse]\nexpression = 'n / gain'\ndescription = 'Inverse scale'\n";
    let run = Document::parse("range", &spec)
        .unwrap()
        .evaluate_generated(&[])
        .unwrap();
    let identity = run.provenance().identity().to_owned();
    assert!(matches!(
        run.replay(&[("gain", 0.0)]),
        Err(DocumentError::Evaluation { .. })
    ));
    assert_eq!(run.provenance().identity(), identity);
    assert_eq!(run.column("inverse").unwrap().row(3).unwrap().value(), 1.5);
    assert_eq!(run.replay(&[]).unwrap().provenance().identity(), identity);
}

#[cfg(unix)]
#[test]
fn identity_distinguishes_non_utf8_locations() {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt, path::PathBuf};
    let a = PathBuf::from(OsString::from_vec(vec![b'x', 0xff]));
    let b = PathBuf::from(OsString::from_vec(vec![b'x', 0xfe]));
    assert_eq!(a.to_string_lossy(), b.to_string_lossy());
    let a = Document::parse(a, IDEAL)
        .unwrap()
        .evaluate_generated(&[])
        .unwrap();
    let b = Document::parse(b, IDEAL)
        .unwrap()
        .evaluate_generated(&[])
        .unwrap();
    assert_ne!(a.provenance().identity(), b.provenance().identity());
}
