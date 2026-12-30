# Authored documents

The schema-1 TOML frontend binds authored names to input fields, scalar
parameters and derived columns. The host supplies data through a
`DataResolver`. Its request contains the document location, authored reference
and joined path. The host decides how to authorize and read the path. The
`documents` example checks a canonical path against an explicit chapter root.

```toml
schema = 1
id = "sensor"
[data]
source = "readings.json"
records = ""
order-by = "n"
step = 1
[parameters]
gain = 2
[symbols]
n = "n"
v = "v"
[derive.change]
expression = "next(v) - v"
description = "Change between readings"
[select.large]
first = "change > gain"
symbol = "n_s"
```

A resolver can supply a JSON array such as
`[{"n":2,"v":5},{"n":1,"v":2}]`. Records are ordered by the validated
coordinate. The change at coordinate 1 is 3 and the selection contains that
coordinate. A missing successor reduces the valid domain by one. Derived
columns may refer forward to other columns. Dependencies are evaluated once
in stable topological order, with declaration order breaking ties. Derived
references retain their upstream rows. A cloned `DocumentRow` retains its
immutable provenance after the evaluation is dropped. Inspect operands to
follow that lineage. A selection compares two numeric
expressions using `<`, `<=`, `==`, `!=`, `>=` or `>`. Its first match
is optional. Comparisons use unrounded values.

Expressions support decimal literals, named paths, explicit groups,
`+`, `-`, `*`, `/`, `log2` and `next(name)`. Unary operators,
implicit multiplication and arbitrary functions are unsupported. Parameters
are finite scalars and cannot be passed to next. Overrides replace declared
parameters only. Symbols affect rendering only. Unit labels are descriptive.
LaTeX uses the supplied coordinate symbol and writes its successor as
`n+1` only for a validated declared unit step with at least two input rows.
Other ordered inputs use successor notation. A column definition retains
the general index. A worked row renders each field and derived operand at
its actual coordinate, including irregular successors. Its scalar evaluation
retains the general notation and full precision. Source spans identify TOML
string literals in UTF-8 bytes. Reference spans identify tokens within the
decoded expression, also in UTF-8 bytes.

The document is limited to 65,536 bytes, 64 parameters, 128 symbols and 64
combined definitions and selections. Dependency depth is limited to 32.
Each expression permits 52 distinct numeric slots, 4096 bytes, 64 opening
parentheses and 64 operators. Input limits and numeric conversion follow
[ordered data](../README.md#ordered-json-data). Required fields are checked
across the input before arithmetic. A failure aborts the run. Previously
returned snapshots remain usable after subsequent resolutions or failures.

Generated domains and resolver-free replay are described in [bounded replay](bounded-replay.md).
