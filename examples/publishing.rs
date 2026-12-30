use mathscribe::{
    CellOrigin, CoordinateRange, DataErrorKind, DataRequest, DataResolver, DataScalar,
    DisplaySettings, Document, DocumentError, DocumentEvaluation, DocumentOrigin, InputSource,
    NumericColumn, PublicationError, PublishedCell, PublishedMath, RowOffset, TableColumn,
    ValueRef,
};
use std::{
    error::Error,
    fmt::Write as _,
    fs, io,
    path::{Path, PathBuf},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

struct Host {
    root: PathBuf,
}
impl DataResolver for Host {
    type Error = io::Error;
    fn resolve(&mut self, request: &DataRequest) -> io::Result<InputSource> {
        let path = fs::canonicalize(request.resolved_path())?;
        if !path.starts_with(&self.root) {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "outside fixture root",
            ));
        }
        let (id, schema) = match path.file_name().and_then(|n| n.to_str()) {
            Some("c2.json") => ("chapter65", "c2"),
            Some("population.json") => ("population", "sample"),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "unknown fixture",
                ));
            }
        };
        InputSource::new(id, "1", schema, &fs::read(path)?).map_err(io::Error::other)
    }
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
fn number(c: &PublishedCell) -> f64 {
    match c.value() {
        DataScalar::Number(n) => *n,
        DataScalar::Integer(n) => *n as f64,
        DataScalar::Text(_) => panic!("expected numeric cell"),
    }
}
fn bits(a: f64, b: f64) {
    assert_eq!(a.to_bits(), b.to_bits());
}
fn math(m: &PublishedMath) -> String {
    format!(
        "<div class=\"equation\"><div class=\"math-scroll\" role=\"region\" aria-label=\"Mathematical expression\" tabindex=\"0\">{}</div><details><summary>LaTeX</summary><code>{}</code></details></div>",
        m.mathml(),
        escape(m.latex())
    )
}
fn origin(c: &PublishedCell) -> String {
    match c.origin() {
        CellOrigin::Raw {
            source,
            path,
            coordinate,
            original_index,
            ordered_index,
        } => format!(
            "{}@{} {} {} coordinate={} original={} ordered={} sha256={}",
            source.id(),
            source.version(),
            source.schema(),
            path,
            coordinate,
            original_index,
            ordered_index,
            source.sha256()
        ),
        CellOrigin::Derived(row) => {
            let mut s = format!(
                "{} coordinate={} original={} ordered={}",
                row.name(),
                row.coordinate(),
                row.original_index(),
                row.ordered_index()
            );
            for op in row.operands() {
                match op.origin() {
                    DocumentOrigin::Field(f) => {
                        write!(
                            s,
                            " | {}={} at {} original={} ordered={} sha256={}",
                            f.path(),
                            f.value(),
                            f.coordinate(),
                            f.original_index(),
                            f.ordered_index(),
                            f.source().sha256()
                        )
                        .unwrap();
                    }
                    DocumentOrigin::Parameter(p) => {
                        write!(s, " | {}={}", p.name(), p.value()).unwrap();
                    }
                    DocumentOrigin::Derived(r) => {
                        write!(s, " | {}={} at {}", r.name(), r.value(), r.coordinate()).unwrap();
                    }
                    _ => unreachable!("unknown operand origin"),
                }
            }
            s
        }
        CellOrigin::Parameter { name } => format!("parameter {name}"),
        _ => String::new(),
    }
}
fn cell_html(c: &PublishedCell) -> String {
    let exact = match c.value() {
        DataScalar::Number(n) => format!("{n}"),
        DataScalar::Integer(n) => n.to_string(),
        DataScalar::Text(s) => s.clone(),
    };
    format!(
        "<td data-value=\"{}\" data-origin=\"{}\" data-run=\"{}\">{}</td>",
        escape(&exact),
        escape(&origin(c)),
        escape(c.run_identity()),
        escape(c.text())
    )
}
fn read_document(root: &Path, name: &str) -> Result<(PathBuf, String)> {
    let path = root.join(name);
    let source = fs::read_to_string(&path)?;
    Ok((path, source))
}
fn selected(run: &DocumentEvaluation, offset: RowOffset) -> Result<PublishedCell> {
    Ok(run.publication().resolve(ValueRef::SelectedField {
        selection: "first-below",
        path: "partial",
        offset,
    })?)
}
fn reconcile(run: &DocumentEvaluation, baseline: &DocumentEvaluation) -> Result<()> {
    let p = run.publication();
    let raw = p.table(
        &[
            TableColumn::Coordinate,
            TableColumn::Field("frequency_hz"),
            TableColumn::Field("midi.number"),
            TableColumn::Field("midi.name"),
        ],
        None,
    )?;
    let old = baseline.publication().table(
        &[
            TableColumn::Field("frequency_hz"),
            TableColumn::Field("midi.number"),
            TableColumn::Field("midi.name"),
        ],
        None,
    )?;
    let derived = p.table(
        &[TableColumn::Coordinate, TableColumn::Column("interval")],
        None,
    )?;
    let hz = p.series(NumericColumn::Field("frequency_hz"), None)?;
    let midi = p.series(NumericColumn::Field("midi.number"), None)?;
    let intervals = p.series(NumericColumn::Column("interval"), None)?;
    assert_eq!(
        (
            raw.domain().len(),
            derived.domain().len(),
            hz.points().len(),
            midi.points().len(),
            intervals.points().len()
        ),
        (33, 32, 33, 33, 32)
    );
    for (i, row) in raw.rows().iter().enumerate() {
        let coordinate = row.coordinate();
        let old_cells = old.rows()[i].cells();
        for j in 1..4 {
            assert_eq!(row.cells()[j].value(), old_cells[j - 1].value());
            if j < 3 {
                bits(number(&row.cells()[j]), number(&old_cells[j - 1]));
            }
            let resolved = p.resolve(match j {
                1 => ValueRef::Field {
                    path: "frequency_hz",
                    coordinate,
                },
                2 => ValueRef::Field {
                    path: "midi.number",
                    coordinate,
                },
                _ => ValueRef::Field {
                    path: "midi.name",
                    coordinate,
                },
            })?;
            assert_eq!(resolved.value(), row.cells()[j].value());
        }
        bits(number(&row.cells()[1]), hz.points()[i].y());
        bits(number(&row.cells()[2]), midi.points()[i].y());
        assert_eq!(hz.points()[i].coordinate(), coordinate);
        for c in row.cells() {
            assert_eq!(c.run_identity(), run.provenance().identity());
            let CellOrigin::Raw {
                source,
                coordinate: n,
                original_index,
                ordered_index,
                ..
            } = c.origin()
            else {
                panic!("raw origin")
            };
            assert_eq!(source, run.input().identity());
            assert_eq!(
                (*n, *original_index, *ordered_index),
                (coordinate, hz.points()[i].original_index(), i)
            );
        }
        if let Some(point) = intervals.points().get(i) {
            let row = run
                .column("interval")
                .ok_or("interval")?
                .row(coordinate)
                .ok_or("row")?;
            bits(point.y(), row.value());
            bits(number(&derived.rows()[i].cells()[1]), row.value());
            bits(
                row.value(),
                baseline
                    .column("interval")
                    .ok_or("baseline")?
                    .row(coordinate)
                    .ok_or("baseline row")?
                    .value(),
            );
            bits(
                number(&p.resolve(ValueRef::Column {
                    name: "interval",
                    coordinate,
                })?),
                row.value(),
            );
            let CellOrigin::Derived(origin) = point.cell().origin() else {
                panic!("derived origin")
            };
            assert_eq!(origin.coordinate(), coordinate);
            assert_eq!(origin.operands().len(), 2);
            for operand in origin.operands() {
                let DocumentOrigin::Field(f) = operand.origin() else {
                    panic!("field operand")
                };
                let expected = coordinate + i64::from(operand.is_next());
                assert_eq!(f.coordinate(), expected);
                bits(f.value(), hz.points()[(expected - 1) as usize].y());
                assert_eq!(f.source(), run.input().identity());
            }
        }
    }
    for name in ["first-below", "first-repeated-key"] {
        let selection = run.selection(name).ok_or("selection")?;
        assert_eq!(selection.domain().len(), 32);
        for hit in selection.rows() {
            assert_eq!(hit.original_index(), (hit.coordinate() - 1) as usize);
            if name == "first-below" {
                bits(
                    hit.left().value(),
                    intervals.points()[hit.ordered_index()].y(),
                );
                bits(
                    hit.right().value(),
                    number(&p.resolve(ValueRef::Parameter("threshold"))?),
                );
            } else {
                bits(hit.left().value(), midi.points()[hit.ordered_index()].y());
                bits(
                    hit.right().value(),
                    midi.points()[hit.ordered_index() + 1].y(),
                );
            }
        }
    }
    let repeated = p.annotation(
        "first-repeated-key",
        NumericColumn::Field("midi.number"),
        None,
    )?;
    let current = p.resolve(ValueRef::SelectedField {
        selection: "first-repeated-key",
        path: "midi.name",
        offset: RowOffset::Current,
    })?;
    let next = p.resolve(ValueRef::SelectedField {
        selection: "first-repeated-key",
        path: "midi.name",
        offset: RowOffset::Next,
    })?;
    assert_eq!(
        (repeated.point().coordinate(), repeated.point().y()),
        (22, 90.0)
    );
    assert_eq!((current.text(), next.text()), ("F♯6", "F♯6"));
    Ok(())
}

fn failures(run: &DocumentEvaluation, spec: &str, host: &mut Host) -> Result<()> {
    let p = run.publication();
    assert!(
        matches!(p.resolve(ValueRef::Field { path: "absent", coordinate: 1 }),
        Err(PublicationError::Data(e)) if e.kind() == &DataErrorKind::MissingField)
    );
    struct Bytes(&'static [u8]);
    impl DataResolver for Bytes {
        type Error = io::Error;
        fn resolve(&mut self, _: &DataRequest) -> io::Result<InputSource> {
            InputSource::new("sample", "1", "sample", self.0).map_err(io::Error::other)
        }
    }
    let tiny = r#"schema=1
id="sample"
[data]
source="sample"
records=""
order-by="n"
[derive.copy]
expression="v"
description="Copy"
[select.none]
first="v > 100"
symbol="s"
"#;
    let doc = Document::parse("sample", tiny)?;
    assert!(
        matches!(doc.evaluate(&mut Bytes(br#"[{"n":1,"v":2},{"n":1,"v":3}]"#), &[]),
        Err(DocumentError::Data(e)) if e.kind() == &DataErrorKind::DuplicateCoordinate)
    );
    let bad = spec.replace(
        "1200 * log2(next(frequency_hz) / frequency_hz)",
        "1 / (threshold - threshold)",
    );
    assert!(
        matches!(Document::parse(host.root.join("chapter65/calculations/harmonics.toml"), &bad)?.evaluate(host, &[]),
        Err(DocumentError::Evaluation { name, .. }) if name == "interval")
    );
    let sample = doc.evaluate(&mut Bytes(br#"[{"n":1,"v":2,"label":"<>&\"'"}]"#), &[])?;
    let s = sample.publication();
    assert!(matches!(
        s.resolve(ValueRef::SelectedCoordinate("none")),
        Err(PublicationError::NoMatch(_))
    ));
    assert!(
        sample
            .selection("none")
            .ok_or("selection")?
            .first()
            .is_none()
    );
    let empty = s.selection("none")?;
    assert_eq!(empty.latex(), r"\text{no match in } D");
    assert!(empty.mathml().contains("no match"));
    let hostile = s.resolve(ValueRef::Field {
        path: "label",
        coordinate: 1,
    })?;
    assert_eq!(hostile.to_html(), "&lt;&gt;&amp;&quot;&#39;");
    assert!(hostile.to_mathml()?.contains("&lt;"));
    let invalid_text = doc.evaluate(&mut Bytes(br#"[{"n":1,"v":2,"label":"bad\u0001"}]"#), &[])?;
    let invalid_cell = invalid_text.publication().resolve(ValueRef::Field {
        path: "label",
        coordinate: 1,
    })?;
    assert!(matches!(
        invalid_cell.to_mathml(),
        Err(PublicationError::InvalidXmlText('\u{1}'))
    ));
    assert!(invalid_cell.text().contains('\u{1}'));
    let near = run.replay(&[("threshold", 98.953)])?;
    for precision in [0, 2, 15] {
        let view = near.with_display_settings(DisplaySettings::new(precision)?);
        let q = view.publication();
        assert_eq!(
            q.resolve(ValueRef::SelectedCoordinate("first-below"))?
                .text(),
            "18"
        );
        let c = q.resolve(ValueRef::Column {
            name: "interval",
            coordinate: 17,
        })?;
        bits(
            number(&c),
            number(&p.resolve(ValueRef::Column {
                name: "interval",
                coordinate: 17,
            })?),
        );
        if precision == 2 {
            assert_eq!(c.text(), "98.95");
        }
    }
    assert_eq!(run.parameters()[0].1, 100.0);
    Ok(())
}

fn chart(original: &DocumentEvaluation, edited: &DocumentEvaluation) -> Result<String> {
    let p = original.publication();
    let range = Some(CoordinateRange::new(14, 24)?);
    let intervals = p.series(NumericColumn::Column("interval"), range)?;
    let midi = p.series(NumericColumn::Field("midi.number"), range)?;
    let x = |n: i64| 78.0 + (n as f64 - 14.0) * 62.0;
    let mut out = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 490\" role=\"img\" aria-labelledby=\"chart-title chart-desc\"><title id=\"chart-title\">Adjacent intervals and supplied MIDI numbers</title><desc id=\"chart-desc\">Two panels over partials 14 through 24. The upper panel shows adjacent intervals in cents with both threshold lines and selected points. The lower panel shows supplied nearest MIDI numbers and the repeated key.</desc>",
    );
    for (top, bottom, low, high, ticks, label, points) in [
        (
            42.0,
            207.0,
            65.0,
            140.0,
            vec![70, 90, 110, 130],
            "Interval · cents",
            intervals
                .points()
                .iter()
                .map(|p| (p.coordinate(), p.y()))
                .collect::<Vec<_>>(),
        ),
        (
            275.0,
            440.0,
            80.0,
            94.0,
            vec![80, 85, 90, 94],
            "Nearest MIDI · number",
            midi.points()
                .iter()
                .map(|p| (p.coordinate(), p.y()))
                .collect(),
        ),
    ] {
        let y = |v: f64| bottom - (v - low) / (high - low) * (bottom - top);
        write!(
            out,
            "<text x=\"78\" y=\"{}\" class=\"axis-title\">{}</text>",
            top - 14.0,
            label
        )?;
        for t in ticks {
            let yy = y(f64::from(t));
            write!(
                out,
                "<path class=\"grid\" d=\"M78 {yy:.2}H698\"/><text x=\"65\" y=\"{:.2}\" text-anchor=\"end\">{t}</text>",
                yy + 4.0
            )?;
        }
        for n in 14..=24 {
            write!(
                out,
                "<text x=\"{:.2}\" y=\"{}\" text-anchor=\"middle\">{n}</text>",
                x(n),
                bottom + 20.0
            )?;
        }
        let poly = points
            .iter()
            .map(|(n, v)| format!("{:.2},{:.2}", x(*n), y(*v)))
            .collect::<Vec<_>>()
            .join(" ");
        write!(out, "<polyline class=\"trace\" points=\"{poly}\"/>")?;
        for (n, v) in points {
            write!(
                out,
                "<circle class=\"dot\" cx=\"{:.2}\" cy=\"{:.2}\" r=\"3.5\"><title>Partial {n}: {v}</title></circle>",
                x(n),
                y(v)
            )?;
        }
        if top < 100.0 {
            for (run, class) in [(original, "original"), (edited, "edited")] {
                let q = run.publication();
                let threshold = q.resolve(ValueRef::Parameter("threshold"))?;
                let a = q.annotation("first-below", NumericColumn::Column("interval"), range)?;
                let yy = y(number(&threshold));
                write!(
                    out,
                    "<path class=\"{class}\" d=\"M78 {yy:.2}H698\"/><circle class=\"{class} marker\" cx=\"{:.2}\" cy=\"{:.2}\" r=\"6\"><title>First below {}: {}</title></circle>",
                    x(a.point().coordinate()),
                    y(a.point().y()),
                    escape(threshold.text()),
                    escape(a.point().cell().text())
                )?;
            }
        } else {
            let a = p.annotation(
                "first-repeated-key",
                NumericColumn::Field("midi.number"),
                range,
            )?;
            write!(
                out,
                "<circle class=\"marker original\" cx=\"{:.2}\" cy=\"{:.2}\" r=\"6\"><title>First repeated key</title></circle>",
                x(a.point().coordinate()),
                y(a.point().y())
            )?;
        }
    }
    out.push_str("<text x=\"388\" y=\"482\" text-anchor=\"middle\">Partial number</text></svg>");
    Ok(out)
}

fn comparison(run: &DocumentEvaluation, label: &str) -> Result<String> {
    let p = run.publication();
    let threshold = p.resolve(ValueRef::Parameter("threshold"))?;
    let here = selected(run, RowOffset::Current)?;
    let next = selected(run, RowOffset::Next)?;
    let interval = p.resolve(ValueRef::SelectedColumn {
        selection: "first-below",
        column: "interval",
    })?;
    let repeated = |offset| {
        p.resolve(ValueRef::SelectedField {
            selection: "first-repeated-key",
            path: "midi.name",
            offset,
        })
    };
    let r0 = repeated(RowOffset::Current)?;
    let r1 = repeated(RowOffset::Next)?;
    let midi = p.resolve(ValueRef::SelectedField {
        selection: "first-repeated-key",
        path: "midi.number",
        offset: RowOffset::Current,
    })?;
    let viewport = Some(CoordinateRange::new(20, 24)?);
    let a = p.annotation("first-below", NumericColumn::Column("interval"), viewport)?;
    let clipped = p.series(NumericColumn::Column("interval"), viewport)?;
    let table = p.table(
        &[TableColumn::Coordinate, TableColumn::Column("interval")],
        viewport,
    )?;
    assert_eq!(clipped.domain().len(), 32);
    assert_eq!(clipped.points().len(), 5);
    assert_eq!(table.rows().len(), 5);
    assert!(!a.visible());
    let last = clipped.points().last().ok_or("empty view")?;
    let CellOrigin::Derived(row) = last.cell().origin() else {
        return Err("missing origin".into());
    };
    let next_operand = row
        .operands()
        .iter()
        .find_map(|o| match o.origin() {
            DocumentOrigin::Field(f) if o.is_next() => Some(f),
            _ => None,
        })
        .ok_or("missing successor")?;
    assert_eq!((last.coordinate(), next_operand.coordinate()), (24, 25));
    let worked = p.worked("interval", a.point().coordinate())?;
    let mut out = format!(
        "<section class=\"comparison\"><h3>{}</h3><p>At {} cents, the first interval below the threshold runs from partial {} to {} and measures {} cents.</p>",
        escape(label),
        threshold.to_html(),
        here.to_html(),
        next.to_html(),
        escape(interval.text())
    );
    write!(
        out,
        "<p>The first repeated piano key occurs at partials {} and {}. ",
        p.resolve(ValueRef::SelectedCoordinate("first-repeated-key"))?
            .to_html(),
        p.resolve(ValueRef::SelectedField {
            selection: "first-repeated-key",
            path: "partial",
            offset: RowOffset::Next,
        })?
        .to_html(),
    )?;
    if r0.value() == r1.value() {
        write!(
            out,
            "Both map to {} (MIDI {}).",
            r0.to_html(),
            midi.to_html()
        )?;
    } else {
        write!(
            out,
            "Their supplied names are {} and {} (MIDI {}).",
            r0.to_html(),
            r1.to_html(),
            midi.to_html()
        )?;
    }
    out.push_str("</p>");
    write!(
        out,
        "{}<details><summary>Selection and clipped view</summary>{}{}<p>Global first: partial {}. Visible in 20–24: {}. The interval at {} uses source partial {}.</p>",
        math(&worked),
        math(&p.selection("first-below")?),
        math(&p.worked("interval", last.coordinate())?),
        a.point().coordinate(),
        a.visible(),
        last.coordinate(),
        next_operand.coordinate()
    )?;
    out.push_str("<table><caption>Visible intervals</caption><thead><tr><th scope=\"col\">Partial</th><th scope=\"col\">Cents</th></tr></thead><tbody>");
    for row in table.rows() {
        out.push_str("<tr>");
        for c in row.cells() {
            out.push_str(&cell_html(c));
        }
        out.push_str("</tr>");
    }
    out.push_str("</tbody></table></details></section>");
    Ok(out)
}

fn full_table(run: &DocumentEvaluation) -> Result<String> {
    let p = run.publication();
    let raw = p.table(
        &[
            TableColumn::Coordinate,
            TableColumn::Field("frequency_hz"),
            TableColumn::Field("midi.number"),
            TableColumn::Field("midi.name"),
        ],
        None,
    )?;
    let intervals = p.series(NumericColumn::Column("interval"), None)?;
    let mut out = String::from(
        "<details><summary>Complete source and interval table</summary><div class=\"scroll\"><table><caption>All supplied partials and computed intervals</caption><thead><tr><th scope=\"col\">Partial</th><th scope=\"col\">Frequency · Hz</th><th scope=\"col\">MIDI</th><th scope=\"col\">Name</th><th scope=\"col\">Interval · cents</th></tr></thead><tbody>",
    );
    for (i, row) in raw.rows().iter().enumerate() {
        out.push_str("<tr>");
        for c in row.cells() {
            out.push_str(&cell_html(c));
        }
        if let Some(point) = intervals.points().get(i) {
            assert_eq!(point.coordinate(), row.coordinate());
            out.push_str(&cell_html(point.cell()));
        } else {
            out.push_str("<td>No successor</td>");
        }
        out.push_str("</tr>");
    }
    out.push_str("</tbody></table></div></details>");
    Ok(out)
}

fn reuse(root: &Path, chapter: &DocumentEvaluation, host: &mut Host) -> Result<String> {
    let (path, spec) = read_document(root, "ideal.toml")?;
    let ideal = Document::parse(path, &spec)?.evaluate_generated(&[])?;
    let series = ideal
        .publication()
        .series(NumericColumn::Column("interval"), None)?;
    let physical = chapter
        .publication()
        .series(NumericColumn::Column("interval"), None)?;
    assert_eq!(series.points().len(), 128);
    let mut max_error = 0.0_f64;
    let mut comparisons = 0;
    for (i, point) in series.points().iter().enumerate() {
        let n = i + 1;
        assert_eq!(point.coordinate(), n as i64);
        assert!((point.y() - 1200.0 * ((n + 1) as f64 / n as f64).log2()).abs() < 1e-9);
        if let Some(actual) = physical.points().get(i) {
            let error = (point.y() - actual.y()).abs();
            assert!(error < 1e-9);
            max_error = max_error.max(error);
            comparisons += 1;
        }
    }
    assert_eq!(comparisons, 32);
    let (path, spec) = read_document(root, "population.toml")?;
    let pop = Document::parse(path, &spec)?.evaluate(host, &[])?;
    let scaled = pop.replay(&[("scale", 2.0)])?;
    let mut out = format!(
        "<section><h2>Another use of the same views</h2><p>The generated ideal has {} intervals. All {} physical intervals agree within 10⁻⁹ cents. Maximum absolute difference: <code>{max_error:e}</code> cents.</p>{}",
        series.points().len(),
        comparisons,
        math(&ideal.publication().equation("interval")?)
    );
    for (run, scale) in [(&pop, 1.0), (&scaled, 2.0)] {
        let p = run.publication();
        let rate = run.column("rate").ok_or("rate")?;
        assert_eq!(rate.dependencies(), &["growth", "elapsed"]);
        let rates = p.series(NumericColumn::Column("rate"), None)?;
        assert_eq!(rates.points().len(), 2);
        write!(
            out,
            "<h3>Population · scale {}</h3>{}",
            p.resolve(ValueRef::Parameter("scale"))?.to_html(),
            math(&p.equation("rate")?)
        )?;
        out.push_str("<table><caption>Growth rates</caption><thead><tr><th scope=\"col\">Sample</th><th scope=\"col\">Rate · log units per day</th></tr></thead><tbody>");
        for (i, point) in rates.points().iter().enumerate() {
            let row = &rate.rows()[i];
            assert_eq!(
                (row.coordinate(), row.original_index()),
                [(1, 1), (2, 2)][i]
            );
            assert!((point.y() - [scale, scale * 2.0 / 3.0][i]).abs() < 1e-14);
            for op in row.operands() {
                let DocumentOrigin::Derived(parent) = op.origin() else {
                    panic!("derived dependency")
                };
                assert_eq!(parent.coordinate(), row.coordinate());
                for leaf in parent.operands() {
                    if let DocumentOrigin::Field(f) = leaf.origin() {
                        assert_eq!(f.source(), run.input().identity());
                        assert_eq!(f.original_index(), [1, 2, 0][(f.coordinate() - 1) as usize]);
                    }
                }
            }
            out.push_str("<tr>");
            out.push_str(&cell_html(
                &p.resolve(ValueRef::Coordinate(point.coordinate()))?,
            ));
            out.push_str(&cell_html(point.cell()));
            out.push_str("</tr>");
        }
        out.push_str("</tbody></table>");
        write!(
            out,
            "{}<p>Selection:</p>{}",
            math(&p.worked("rate", rates.points()[0].coordinate())?),
            math(&p.selection("slow")?)
        )?;
    }
    assert_eq!(
        pop.selection("slow")
            .ok_or("slow")?
            .first()
            .ok_or("match")?
            .coordinate(),
        2
    );
    assert!(scaled.selection("slow").ok_or("slow")?.first().is_none());
    assert!(matches!(
        scaled
            .publication()
            .resolve(ValueRef::SelectedCoordinate("slow")),
        Err(PublicationError::NoMatch(_))
    ));
    out.push_str("</section>");
    Ok(out)
}

/// Render the complete offline reading from a fixture root.
pub fn render(root: &Path) -> Result<String> {
    let root = fs::canonicalize(root)?;
    let (path, spec) = read_document(&root, "chapter65/calculations/harmonics.toml")?;
    let needle = "threshold = 100";
    assert_eq!(spec.matches(needle).count(), 1);
    let edited = spec.replacen(needle, "threshold = 90", 1);
    let mut host = Host { root };
    let original = Document::parse(&path, &spec)?.evaluate(&mut host, &[])?;
    let changed = Document::parse(&path, &edited)?.evaluate(&mut host, &[])?;
    let replay = original.replay(&[("threshold", 90.0)])?;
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
        original.replay(&[])?.provenance().identity(),
        original.provenance().identity()
    );
    for (run, expected) in [(&original, 17), (&changed, 19), (&replay, 19)] {
        assert_eq!(run.input().identity(), original.input().identity());
        reconcile(run, &original)?;
        let p = run.publication();
        assert_eq!(
            p.resolve(ValueRef::SelectedCoordinate("first-below"))?
                .text(),
            expected.to_string()
        );
        let next = selected(run, RowOffset::Next)?;
        assert_eq!(next.text(), (expected + 1).to_string());
        assert_eq!(
            p.equation("interval")?.latex(),
            original.publication().equation("interval")?.latex()
        );
    }
    failures(&original, &spec, &mut host)?;
    let p = original.publication();
    let mut out = String::from(
        r#"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"/><meta name="viewport" content="width=device-width, initial-scale=1"/>
<title>One calculation. Every view.</title>
<style>
:root{color-scheme:light;--paper:#f7f4ec;--ink:#202d30;--muted:#526368;--teal:#006b67;--amber:#a34d12;--rule:#c9d2ca}
*{box-sizing:border-box}body{margin:0;background:var(--paper);color:var(--ink);font:1.05rem/1.65 system-ui,-apple-system,sans-serif}
main{max-width:60rem;margin:auto;padding:clamp(1rem,4vw,3.5rem)}header{padding:1rem 0 2rem;border-bottom:2px solid var(--ink)}
.eyebrow{font-size:.78rem;text-transform:uppercase;letter-spacing:.16em;color:var(--teal);font-weight:700}
h1,h2,h3{line-height:1.16;overflow-wrap:anywhere}h1,h2{font-family:Georgia,serif;font-weight:500}h1{font-size:clamp(2.4rem,7vw,5rem);letter-spacing:-.045em;margin:.3em 0}
h2{font-size:clamp(1.8rem,4vw,2.8rem);margin:0 0 .6em}h3{font-size:1.18rem}p{max-width:70ch}section,figure{margin:2.4rem 0}figure{margin-inline:0}
.compare{display:grid;grid-template-columns:minmax(0,1fr);gap:1.5rem}
.comparison{margin:0;padding:0 1rem;border-left:3px solid var(--teal)}.comparison:nth-child(2){border-color:var(--amber)}
.math-scroll,.scroll{overflow-x:auto;max-width:100%}.equation{padding:.6rem 0}.math-scroll:focus-visible{outline:2px solid var(--teal);outline-offset:2px}math{font-size:1.15em}
@media(max-width:40rem){.math-scroll{padding-bottom:.4rem}.equation:has(.math-scroll) .math-scroll{overscroll-behavior-x:contain}}
code{font-size:.86em;overflow-wrap:anywhere;white-space:pre-wrap}details{margin:.65rem 0}summary{cursor:pointer;color:var(--teal);font-weight:600}
svg{width:100%;height:auto;display:block;background:#fffdf7;border:1px solid var(--rule);border-radius:.5rem}
svg text{fill:var(--muted);font:13px system-ui,sans-serif}.axis-title{font-weight:700;fill:var(--ink)}.grid{stroke:var(--rule);stroke-width:1}.trace{stroke:var(--teal);fill:none;stroke-width:2.5}.dot{fill:var(--teal)}
.original{stroke:var(--teal);fill:none;stroke-width:2;stroke-dasharray:6 4}.edited{stroke:var(--amber);fill:none;stroke-width:2;stroke-dasharray:6 4}
.marker{stroke:white;stroke-width:2;stroke-dasharray:none}.marker.original{fill:var(--teal)}.marker.edited{fill:var(--amber)}
figcaption,small{color:var(--muted)}table{border-collapse:collapse;width:100%;font-variant-numeric:tabular-nums;font-size:.94rem}
caption{text-align:left;font-weight:700;padding:.5rem 0}th,td{text-align:left;padding:.45rem .6rem;border-bottom:1px solid var(--rule)}th{vertical-align:bottom}
main > section + section{border-top:1px solid var(--rule);padding-top:2rem}.legend{color:var(--teal)}.amber{color:var(--amber)}
</style></head><body><main>
<header><div class="eyebrow">Mathscribe · Chapter 65</div><h1>One calculation. Every view.</h1>
<p>In the harmonic series of C2, when does the interval between neighbouring partials first fall below the chosen threshold? When do two neighbours first round to the same piano key? Follow one source edit through the calculation, its words, notation and chart.</p>
<small>This specimen illustrates interval thresholds and rounded keys. It does not establish a hearing limit.</small></header>
<section><h2>The interval</h2><p>The interval uses the ratio of the next frequency to the current frequency, expressed in cents.</p><small>On narrow screens, focus a mathematical expression and scroll horizontally if needed.</small>"#,
    );
    out.push_str(&math(&p.equation("interval")?));
    out.push_str("</section><section><h2>Change the threshold</h2><div class=\"compare\">");
    out.push_str(&comparison(&original, "Original source")?);
    out.push_str(&comparison(&changed, "Edited source")?);
    out.push_str("</div><details><summary>Replay of the original snapshot</summary>");
    out.push_str(&comparison(&replay, "Parameter override")?);
    out.push_str("</details></section><section><h2>Read the neighbourhood</h2><figure>");
    out.push_str(&chart(&original, &changed)?);
    out.push_str("<figcaption><span class=\"legend\">Teal</span> marks the original threshold and first match. <span class=\"amber\">Amber</span> marks the edited threshold and first match. The lower panel uses the supplied nearest MIDI numbers.</figcaption></figure>");
    out.push_str("<p>The chart window covers partials 14–24. The narrower 20–24 view above preserves the global selection, even outside that window.</p>");
    out.push_str(&full_table(&original)?);
    out.push_str("</section>");
    out.push_str(&reuse(&host.root.clone(), &original, &mut host)?);
    out.push_str("<section><h2>Provenance</h2>");
    for (label, run) in [
        ("Original", &original),
        ("Edited", &changed),
        ("Replay", &replay),
    ] {
        let v = run.provenance();
        write!(
            out,
            "<details><summary>{}</summary><p>Document {} · schema {} · {}</p><p>Source <code>{}</code></p><p>Input {} · version {} · schema {} · <code>{}</code></p><p>Run <code>{}</code></p><p>Parameters {} · display {} decimal places</p><p><code>{}</code></p></details>",
            escape(label),
            escape(v.document_id()),
            v.schema(),
            escape(v.software()),
            escape(v.source_sha256()),
            escape(v.input().id()),
            escape(v.input().version()),
            escape(v.input().schema()),
            escape(v.input().sha256()),
            escape(v.identity()),
            escape(&format!("{:?}", v.parameters())),
            v.display().decimal_places(),
            escape(&v.location().display().to_string())
        )?;
    }
    out.push_str("</section></main></body></html>");
    Ok(out)
}

fn main() -> Result<()> {
    let output = std::env::args_os()
        .nth(1)
        .ok_or("usage: publishing OUTPUT.html")?;
    let html = render(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures"))?;
    fs::write(&output, html)?;
    println!("Wrote {}", Path::new(&output).display());
    Ok(())
}
