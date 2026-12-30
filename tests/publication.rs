use mathscribe::{
    CellOrigin, CoordinateRange, DataErrorKind, DataRequest, DataResolver, DataScalar,
    DisplaySettings, Document, DocumentEvaluation, InputSource, NumericColumn, OrderedData,
    PublicationError, RowOffset, TableColumn, ValueRef,
};
use std::io;

const SPEC: &str = include_str!("fixtures/chapter65/calculations/harmonics.toml");
const DATA: &[u8] = include_bytes!("fixtures/chapter65/data/c2.json");

struct Host<'a>(&'a [u8]);
impl DataResolver for Host<'_> {
    type Error = io::Error;
    fn resolve(&mut self, _: &DataRequest) -> Result<InputSource, Self::Error> {
        InputSource::new("chapter65", "1", "c2", self.0).map_err(io::Error::other)
    }
}
fn chapter() -> DocumentEvaluation {
    Document::parse("chapter/calculations/harmonics.toml", SPEC)
        .unwrap()
        .evaluate(&mut Host(DATA), &[])
        .unwrap()
}
fn number(cell: &mathscribe::PublishedCell) -> f64 {
    match cell.value() {
        DataScalar::Number(n) => *n,
        DataScalar::Integer(n) => *n as f64,
        DataScalar::Text(_) => panic!("numeric cell"),
    }
}

#[test]
fn chapter_views_preserve_values_and_lineage() {
    let run = chapter();
    let data = OrderedData::from_json(run.input().clone(), "series", "partial", Some(1)).unwrap();
    let p = run.publication();
    let raw = p
        .table(
            &[
                TableColumn::Coordinate,
                TableColumn::Field("frequency_hz"),
                TableColumn::Field("midi.number"),
                TableColumn::Field("midi.name"),
            ],
            None,
        )
        .unwrap();
    assert_eq!(raw.domain().len(), 33);
    assert_eq!(raw.rows().len(), 33);
    let table = p
        .table(
            &[
                TableColumn::Coordinate,
                TableColumn::Field("midi.name"),
                TableColumn::Column("interval"),
            ],
            None,
        )
        .unwrap();
    let series = p.series(NumericColumn::Column("interval"), None).unwrap();
    let frequency = p
        .series(NumericColumn::Field("frequency_hz"), None)
        .unwrap();
    assert_eq!(table.domain(), series.domain());
    assert_eq!(series.domain().len(), 32);
    assert_eq!(frequency.points().len(), 33);
    for (i, row) in raw.rows().iter().enumerate() {
        let input = &data.rows()[i];
        assert_eq!(row.coordinate(), input.coordinate());
        assert_eq!(
            number(&row.cells()[1]).to_bits(),
            input.number("frequency_hz").unwrap().to_bits()
        );
        assert_eq!(
            number(&row.cells()[2]).to_bits(),
            input.number("midi.number").unwrap().to_bits()
        );
        assert!(matches!(row.cells()[3].value(), DataScalar::Text(_)));
        for cell in row.cells() {
            assert_eq!(cell.run_identity(), run.provenance().identity());
            assert_eq!(cell.display(), run.provenance().display());
            let CellOrigin::Raw {
                source,
                coordinate,
                original_index,
                ordered_index,
                ..
            } = cell.origin()
            else {
                panic!("raw")
            };
            assert_eq!(source, input.source());
            assert_eq!(
                (*coordinate, *original_index, *ordered_index),
                (input.coordinate(), input.original_index(), i)
            );
        }
        assert_eq!(
            frequency.points()[i].y().to_bits(),
            input.number("frequency_hz").unwrap().to_bits()
        );
    }
    for (i, point) in series.points().iter().enumerate() {
        let row = &run.column("interval").unwrap().rows()[i];
        assert_eq!(point.y().to_bits(), row.value().to_bits());
        assert_eq!(
            number(&table.rows()[i].cells()[2]).to_bits(),
            row.value().to_bits()
        );
        assert_eq!(point.cell().unit(), Some("cents"));
        let CellOrigin::Derived(origin) = point.cell().origin() else {
            panic!("derived")
        };
        assert_eq!(origin.operands().len(), 2);
        assert_eq!(
            (
                point.coordinate(),
                point.original_index(),
                point.ordered_index()
            ),
            (row.coordinate(), row.original_index(), row.ordered_index())
        );
    }
    assert_eq!(
        p.resolve(ValueRef::Parameter("threshold")).unwrap().text(),
        "100.00"
    );
    assert_eq!(
        p.resolve(ValueRef::SelectedCoordinate("first-below"))
            .unwrap()
            .text(),
        "17"
    );
    assert_eq!(
        p.resolve(ValueRef::SelectedColumn {
            selection: "first-below",
            column: "interval"
        })
        .unwrap()
        .text(),
        "98.95"
    );
    assert_eq!(
        p.resolve(ValueRef::SelectedField {
            selection: "first-repeated-key",
            path: "midi.name",
            offset: RowOffset::Current
        })
        .unwrap()
        .text(),
        "F♯6"
    );
    assert_eq!(
        p.resolve(ValueRef::SelectedField {
            selection: "first-repeated-key",
            path: "midi.name",
            offset: RowOffset::Next
        })
        .unwrap()
        .text(),
        "F♯6"
    );
}

#[test]
fn clipping_and_replay_do_not_move_global_selection_or_operands() {
    let run = chapter();
    let viewport = Some(CoordinateRange::new(20, 24).unwrap());
    let series = run
        .publication()
        .series(NumericColumn::Column("interval"), viewport)
        .unwrap();
    assert_eq!(series.domain().len(), 32);
    assert_eq!(series.points().len(), 5);
    let CellOrigin::Derived(row) = series.points()[4].cell().origin() else {
        panic!("derived")
    };
    assert!(row.operands().iter().any(
        |o| matches!(o.origin(), mathscribe::DocumentOrigin::Field(f) if f.coordinate() == 25)
    ));
    for (snapshot, expected) in [
        (&run, 17),
        (&run.replay(&[("threshold", 90.0)]).unwrap(), 19),
    ] {
        let annotation = snapshot
            .publication()
            .annotation("first-below", NumericColumn::Column("interval"), viewport)
            .unwrap();
        assert!(!annotation.visible());
        assert_eq!(annotation.matched().coordinate(), expected);
        assert_eq!(annotation.point().coordinate(), expected);
        assert_eq!(annotation.run_identity(), snapshot.provenance().identity());
        let repeated = snapshot
            .publication()
            .annotation(
                "first-repeated-key",
                NumericColumn::Field("midi.number"),
                viewport,
            )
            .unwrap();
        assert!(repeated.visible());
        assert_eq!(
            (repeated.point().coordinate(), repeated.point().y()),
            (22, 90.0)
        );
        assert_eq!(
            (
                repeated.matched().left().value(),
                repeated.matched().right().value()
            ),
            (90.0, 90.0)
        );
    }
    let near = run.replay(&[("threshold", 98.953)]).unwrap();
    let rounded = near.with_display_settings(DisplaySettings::new(2).unwrap());
    assert_eq!(
        rounded
            .publication()
            .annotation("first-below", NumericColumn::Column("interval"), viewport)
            .unwrap()
            .point()
            .coordinate(),
        18
    );
    assert_eq!(
        rounded
            .publication()
            .resolve(ValueRef::Column {
                name: "interval",
                coordinate: 17
            })
            .unwrap()
            .text(),
        "98.95"
    );
    let retained = run
        .publication()
        .resolve(ValueRef::Column {
            name: "interval",
            coordinate: 17,
        })
        .unwrap();
    drop(run);
    assert_eq!(retained.text(), "98.95");
    assert!(matches!(retained.origin(), CellOrigin::Derived(_)));
}

struct Sensor;
impl DataResolver for Sensor {
    type Error = io::Error;
    fn resolve(&mut self, _: &DataRequest) -> Result<InputSource, Self::Error> {
        InputSource::new("sensor","1","sample",br#"[{"n":9,"v":3.5,"label":"<>&\"'\\{}$#%_^~"},{"n":2,"v":2.5,"label":"first"},{"n":5,"v":-0.01,"label":null}]"#)
            .map_err(io::Error::other)
    }
}
fn sensor() -> DocumentEvaluation {
    Document::parse(
        "sensor",
        r#"schema=1
id="sensor"
[data]
source="sensor"
records=""
order-by="n"
[parameters]
threshold=10
[derive.change]
expression="next(v) - v"
description="Change"
[select.first]
first="v < threshold"
symbol="s"
[select.none]
first="v < threshold - 100"
symbol="z"
"#,
    )
    .unwrap()
    .evaluate(&mut Sensor, &[])
    .unwrap()
}
#[test]
fn irregular_offsets_formatting_and_errors() {
    let run = sensor().with_display_settings(DisplaySettings::new(0).unwrap());
    let p = run.publication();
    let next = p
        .resolve(ValueRef::SelectedField {
            selection: "first",
            path: "n",
            offset: RowOffset::Next,
        })
        .unwrap();
    assert_eq!(next.text(), "5");
    let cell = p
        .resolve(ValueRef::Field {
            path: "label",
            coordinate: 9,
        })
        .unwrap();
    assert_eq!(cell.to_html(), "&lt;&gt;&amp;&quot;&#39;\\{}$#%_^~");
    let latex = cell.to_latex();
    for escaped in [
        r"\textbackslash{}",
        r"\{",
        r"\}",
        r"\$",
        r"\#",
        r"\%",
        r"\_",
        r"\textasciicircum{}",
        r"\textasciitilde{}",
    ] {
        assert!(latex.contains(escaped), "{latex}");
    }
    assert_eq!(
        p.resolve(ValueRef::Field {
            path: "v",
            coordinate: 2
        })
        .unwrap()
        .text(),
        "2"
    );
    assert_eq!(
        p.resolve(ValueRef::Field {
            path: "v",
            coordinate: 9
        })
        .unwrap()
        .text(),
        "4"
    );
    assert_eq!(
        p.resolve(ValueRef::Field {
            path: "v",
            coordinate: 5
        })
        .unwrap()
        .text(),
        "-0"
    );
    assert!(matches!(
        p.resolve(ValueRef::SelectedCoordinate("none")),
        Err(PublicationError::NoMatch(_))
    ));
    assert!(run.selection("none").unwrap().first().is_none());
    assert!(matches!(
        p.annotation("none", NumericColumn::Field("v"), None),
        Err(PublicationError::NoMatch(_))
    ));
    assert!(matches!(
        p.resolve(ValueRef::Coordinate(3)),
        Err(PublicationError::UnavailableCoordinate(3))
    ));
    assert!(matches!(
        p.resolve(ValueRef::Column {
            name: "change",
            coordinate: 9
        }),
        Err(PublicationError::UnavailableCoordinate(9))
    ));
    assert!(matches!(
        CoordinateRange::new(4, 3),
        Err(PublicationError::InvalidRange { .. })
    ));
    assert!(matches!(
        p.table(&[], None),
        Err(PublicationError::InvalidProjection)
    ));
    assert!(matches!(
        p.series(
            NumericColumn::Column("bad"),
            Some(CoordinateRange::new(100, 101).unwrap())
        ),
        Err(PublicationError::UnknownName(_))
    ));
    assert!(
        matches!(p.series(NumericColumn::Field("label"),None),Err(PublicationError::Data(e)) if e.kind()==&DataErrorKind::WrongType)
    );
    for (path, kind) in [
        ("label", DataErrorKind::NullField),
        ("missing", DataErrorKind::MissingField),
        ("v.x", DataErrorKind::WrongType),
        ("bad..path", DataErrorKind::InvalidPath),
    ] {
        let Err(PublicationError::Data(e)) = p.resolve(ValueRef::Field {
            path,
            coordinate: 5,
        }) else {
            panic!("data error")
        };
        assert_eq!(e.kind(), &kind);
        assert_eq!(e.field(), Some(path));
        assert_eq!(e.coordinate(), Some(5));
    }
    assert!(matches!(
        p.table(
            &[TableColumn::Field("missing"), TableColumn::Column("change")],
            None
        ),
        Err(PublicationError::Data(_))
    ));
}

#[test]
fn scalar_fidelity_and_empty_domains() {
    let bytes = br#"[{"n":1,"z":-0,"a":9007199254740991,"bad":9007199254740992,"tiny":1e-999,"flag":true}]"#;
    let source = InputSource::new("sensor", "1", "sample", bytes).unwrap();
    let data = OrderedData::from_json(source, "", "n", None).unwrap();
    let row = &data.rows()[0];
    let DataScalar::Number(zero) = row.scalar("z").unwrap() else {
        panic!("signed zero")
    };
    assert_eq!(zero.to_bits(), row.number("z").unwrap().to_bits());
    assert_eq!(
        row.scalar("a").unwrap(),
        DataScalar::Integer(9_007_199_254_740_991)
    );
    for (path, kind) in [
        ("bad", DataErrorKind::InexactInteger),
        ("tiny", DataErrorKind::UnrepresentableNumber),
        ("flag", DataErrorKind::WrongType),
    ] {
        let error = row.scalar(path).unwrap_err();
        assert_eq!(error.kind(), &kind);
        assert_eq!(
            (error.field(), error.coordinate(), error.original_index()),
            (Some(path), Some(1), Some(0))
        );
    }
    let doc = Document::parse(
        "empty",
        r#"schema=1
id="empty"
[data]
source="empty"
records=""
order-by="n"
[derive.copy]
expression="n"
description="Copy"
[select.first]
first="copy > 0"
symbol="s"
"#,
    )
    .unwrap();
    let run = doc.evaluate(&mut Host(b"[]"), &[]).unwrap();
    let p = run.publication();
    assert!(
        p.table(&[TableColumn::Column("copy")], None)
            .unwrap()
            .rows()
            .is_empty()
    );
    assert!(
        p.series(NumericColumn::Column("copy"), None)
            .unwrap()
            .points()
            .is_empty()
    );
    assert!(matches!(
        p.table(&[TableColumn::Column("absent")], None),
        Err(PublicationError::UnknownName(_))
    ));
    assert!(matches!(
        p.annotation("first", NumericColumn::Column("copy"), None),
        Err(PublicationError::NoMatch(_))
    ));
}

#[test]
fn selected_final_row_has_no_successor() {
    let spec = r#"schema=1
id="last"
[data]
source="last"
records=""
order-by="n"
[select.last]
first="n > 8"
symbol="s"
"#;
    let run = Document::parse("last", spec)
        .unwrap()
        .evaluate(&mut Host(br#"[{"n":9},{"n":2}]"#), &[])
        .unwrap();
    assert!(matches!(
        run.publication().resolve(ValueRef::SelectedField {
            selection: "last",
            path: "n",
            offset: RowOffset::Next,
        }),
        Err(PublicationError::UnavailableCoordinate(9))
    ));
}
