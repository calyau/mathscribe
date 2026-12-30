use mathscribe::{DataErrorKind as K, InputSource, OrderedData};

fn source(text: &str) -> InputSource {
    InputSource::new("test", "v1", "schema", text.as_bytes()).unwrap()
}

fn load(
    text: &str,
    records: &str,
    coordinate: &str,
    step: Option<i64>,
) -> Result<OrderedData, mathscribe::DataError> {
    OrderedData::from_json(source(text), records, coordinate, step)
}

#[test]
fn source_identity_and_ownership() {
    let input = {
        let mut bytes = b"abc".to_vec();
        let input = InputSource::new("id", "v1", "schema", &bytes).unwrap();
        bytes.fill(0);
        input
    };
    assert!(!format!("{input:?}").is_empty());
    assert_eq!(input.bytes(), b"abc");
    let identity = input.identity().clone();
    assert_eq!(identity.id(), "id");
    assert_eq!(identity.version(), "v1");
    assert_eq!(identity.schema(), "schema");
    assert_eq!(
        identity.sha256(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(input.clone().identity(), &identity);
    assert_ne!(
        InputSource::new("id", "v1", "schema", b"abd")
            .unwrap()
            .identity(),
        &identity
    );
    assert_ne!(
        InputSource::new("id", "v2", "schema", b"abc")
            .unwrap()
            .identity(),
        &identity
    );
}

#[test]
fn nested_rows_and_original_positions() {
    let data = load(r#"{"data":{"rows":[{"n":3,"v":{"x":30},"extra":true},{"n":1,"v":{"x":10}},{"n":2,"v":{"x":20}}]}}"#, "data.rows", "n", Some(1)).unwrap();
    assert_eq!(data.records_path(), "data.rows");
    assert_eq!(data.coordinate_path(), "n");
    assert_eq!(data.declared_step(), Some(1));
    assert!(data.has_unit_step());
    assert_eq!(data.len(), 3);
    assert!(!data.is_empty());
    for (row, (coord, index)) in data.rows().iter().zip([(1, 1), (2, 2), (3, 0)]) {
        assert_eq!(row.coordinate(), coord);
        assert_eq!(row.original_index(), index);
        assert_eq!(row.source(), data.source());
        assert_eq!(row.number("v.x").unwrap(), (coord * 10) as f64);
        let raw: serde_json::Value = serde_json::from_str(row.raw_json()).unwrap();
        assert_eq!(raw["n"], coord);
    }
    assert!(data.rows()[2].raw_json().contains("\"extra\":true"));
    let empty = load("[]", "", "n", Some(1)).unwrap();
    assert!(empty.is_empty());
    assert!(!empty.has_unit_step());
    assert!(
        !load(r#"[{"n":1}]"#, "", "n", Some(1))
            .unwrap()
            .has_unit_step()
    );
}

#[test]
fn all_producer_bits() {
    let bytes = include_bytes!("fixtures/chapter65-c2.json");
    let input = InputSource::new("chapter65", "1", "c2", bytes).unwrap();
    assert_eq!(
        input.identity().sha256(),
        "b259211e8547f9c5cd3678e5cca6e6947ee66745dc82aad1cea5b5ca4d3596a5"
    );
    let data = OrderedData::from_json(input, "series", "partial", Some(1)).unwrap();
    assert_eq!(data.len(), 33);
    let bits: Vec<(usize, String, u64)> =
        serde_json::from_str(include_str!("fixtures/chapter65-numeric-bits.json")).unwrap();
    assert_eq!(bits.len(), 297);
    let mut counts = [0; 33];
    for (index, field, expected) in bits {
        let row = data
            .rows()
            .iter()
            .find(|r| r.original_index() == index)
            .unwrap();
        assert_eq!(
            row.number(&field).unwrap().to_bits(),
            expected,
            "row {index}, {field}"
        );
        counts[index] += 1;
    }
    assert_eq!(counts, [9; 33]);
}

#[test]
fn numeric_edges() {
    let data = load(r#"[{"n":1,"neg":-0,"tiny":1e-9999,"zero":-0.0,"ulp":1.0000000000000002,"max":1.7976931348623157e308,"inf":1e9999,"lo":-9007199254740991,"hi":9007199254740991,"badlo":-9007199254740992,"badhi":9007199254740992,"s":"2","b":true,"nil":null}]"#, "", "n", None).unwrap();
    let row = &data.rows()[0];
    assert_eq!(row.number("neg").unwrap().to_bits(), (-0.0f64).to_bits());
    assert_eq!(row.number("zero").unwrap().to_bits(), (-0.0f64).to_bits());
    assert_eq!(
        row.number("ulp").unwrap().to_bits(),
        1.0000000000000002f64.to_bits()
    );
    assert_eq!(row.number("max").unwrap(), f64::MAX);
    assert_eq!(row.number("lo").unwrap(), -9007199254740991.0);
    assert_eq!(row.number("hi").unwrap(), 9007199254740991.0);
    for (field, kind) in [
        ("tiny", K::UnrepresentableNumber),
        ("inf", K::NonFinite),
        ("badlo", K::InexactInteger),
        ("badhi", K::InexactInteger),
        ("s", K::WrongType),
        ("b", K::WrongType),
        ("nil", K::NullField),
        ("absent", K::MissingField),
    ] {
        let error = row.number(field).unwrap_err();
        assert_eq!(error.kind(), &kind);
        assert_eq!(error.source_id(), Some("test"));
        assert_eq!(error.field(), Some(field));
        assert_eq!(error.original_index(), Some(0));
        assert_eq!(error.coordinate(), Some(1));
        assert!(error.to_string().contains(field));
    }
}

#[test]
fn coordinate_and_step_safety() {
    let data = load(
        r#"[{"n":9007199254740991},{"n":-9007199254740991}]"#,
        "",
        "n",
        None,
    )
    .unwrap();
    assert_eq!(data.rows()[0].coordinate(), -9007199254740991);
    assert!(!data.has_unit_step());
    for token in [
        "9007199254740992",
        "-9007199254740992",
        "1.0",
        "1e0",
        "\"1\"",
        "true",
    ] {
        let error = load(&format!("[{{\"n\":{token}}}]"), "", "n", None).unwrap_err();
        assert_eq!(error.kind(), &K::InvalidCoordinate);
        assert_eq!(error.original_index(), Some(0));
        assert_eq!(error.field(), Some("n"));
        assert_eq!(error.coordinate(), None);
    }
    assert_eq!(
        load(r#"[{"n":1},{"n":1}]"#, "", "n", None)
            .unwrap_err()
            .kind(),
        &K::DuplicateCoordinate
    );
    assert_eq!(
        load(r#"[{"n":1},{"n":3},{"n":3}]"#, "", "n", Some(1))
            .unwrap_err()
            .kind(),
        &K::DuplicateCoordinate
    );
    for step in [0, -1] {
        assert_eq!(
            load("not json", "", "n", Some(step)).unwrap_err().kind(),
            &K::InvalidStep
        );
    }
    assert_eq!(
        load(r#"[{"n":1},{"n":3}]"#, "", "n", Some(1))
            .unwrap_err()
            .kind(),
        &K::StepMismatch {
            expected: 2,
            actual: 3
        }
    );
    assert_eq!(
        load(r#"[{"n":1},{"n":2}]"#, "", "n", Some(i64::MAX))
            .unwrap_err()
            .kind(),
        &K::StepOverflow
    );
    assert!(load(r#"[{"n":9007199254740991}]"#, "", "n", Some(i64::MAX)).is_ok());
    assert!(load(r#"[{"n":3},{"n":1}]"#, "", "n", Some(2)).is_ok());
    assert!(
        !load(r#"[{"n":3},{"n":1}]"#, "", "n", Some(2))
            .unwrap()
            .has_unit_step()
    );
}

#[test]
fn duplicate_and_ambiguous_members() {
    let input = source(r#"{"metadata":{"a":1,"a":2},"rows":[]}"#);
    for _ in 0..2 {
        let error = OrderedData::from_json(input.clone(), "rows", "n", None).unwrap_err();
        assert_eq!(error.kind(), &K::DuplicateMember("$.metadata.a".into()));
        assert_eq!(error.source_id(), Some("test"));
        assert_eq!(error.field(), Some("$.metadata.a"));
    }
    let err = load(r#"[{"n":1,"a":{"b":2},"a.b":3}]"#, "", "n", None)
        .unwrap()
        .rows()[0]
        .number("a.b")
        .unwrap_err();
    assert_eq!(err.kind(), &K::AmbiguousPath);
    let data = load(r#"[{"n":1,"a.b":3}]"#, "", "n", None).unwrap();
    assert_eq!(
        data.rows()[0].number("a.b.c").unwrap_err().kind(),
        &K::AmbiguousPath
    );
    let data = load(r#"[{"n":1,"a":{"b.c":2}}]"#, "", "n", None).unwrap();
    assert_eq!(
        data.rows()[0].number("a.b.c").unwrap_err().kind(),
        &K::AmbiguousPath
    );
    assert_eq!(
        load("[null]", "", "n", None).unwrap_err().kind(),
        &K::WrongType
    );
    assert_eq!(
        load(r#"[{"n":null}]"#, "", "n", None).unwrap_err().kind(),
        &K::NullField
    );
    assert_eq!(
        load("{", "", "n", None).unwrap_err().kind(),
        &K::InvalidJson
    );
    let data = load(
        r#"[{"n":1,"x":{"$serde_json::private::Number":"3"}}]"#,
        "",
        "n",
        None,
    )
    .unwrap();
    assert_eq!(
        data.rows()[0].number("x").unwrap_err().kind(),
        &K::WrongType
    );
}

#[test]
fn exact_resource_limits() {
    let label = "é".repeat(128);
    assert!(InputSource::new(&label, "v", "s", b"").is_ok());
    assert!(
        matches!(InputSource::new(&format!("{label}x"), "v", "s", b"").unwrap_err().kind(), K::InvalidMetadata(s) if s == "id")
    );
    assert!(
        matches!(InputSource::new("id", "\n", "", b"").unwrap_err().kind(), K::InvalidMetadata(s) if s == "version")
    );
    assert!(InputSource::new("id", "v", "s", &vec![b' '; 1_048_576]).is_ok());
    assert_eq!(
        InputSource::new("id", "v", "s", &vec![b' '; 1_048_577])
            .unwrap_err()
            .kind(),
        &K::LimitExceeded
    );
    let nested = |n: usize| {
        format!(
            r#"{{"rows":[],"quoted":"[{{\"","nest":{}0{}}}"#,
            "[".repeat(n),
            "]".repeat(n)
        )
    };
    assert!(load(&nested(63), "rows", "n", None).is_ok());
    assert_eq!(
        load(&nested(64), "rows", "n", None).unwrap_err().kind(),
        &K::LimitExceeded
    );
    let rows = |n: usize| {
        format!(
            "[{}]",
            (0..n)
                .map(|i| format!(r#"{{"n":{i}}}"#))
                .collect::<Vec<_>>()
                .join(",")
        )
    };
    assert_eq!(load(&rows(4096), "", "n", None).unwrap().len(), 4096);
    assert_eq!(
        load(&rows(4097), "", "n", None).unwrap_err().kind(),
        &K::LimitExceeded
    );
    let path = "x".repeat(255);
    assert_eq!(load("[]", "", &path, None).unwrap().len(), 0);
    assert_eq!(
        load("[]", "", &(path + "x"), None).unwrap_err().kind(),
        &K::LimitExceeded
    );
    let segments = vec!["x"; 16].join(".");
    assert!(load("[]", "", &segments, None).is_ok());
    assert_eq!(
        load("[]", "", &(segments + ".x"), None).unwrap_err().kind(),
        &K::LimitExceeded
    );
    for path in ["", "1x", "a..b", "a.é", "a-b"] {
        assert_eq!(
            load("[]", "", path, None).unwrap_err().kind(),
            &K::InvalidPath
        );
    }
}
