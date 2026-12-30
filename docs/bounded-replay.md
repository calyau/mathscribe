# Bounded domains and replay

Schema 1 accepts exactly one of `[data]` and `[domain]`. A domain names an
independent integer coordinate and supplies inclusive start/end bounds and a
positive step. Only reachable coordinates are included. Bounds and step must be
safe integers in the binary64 range and the count may not exceed 4096.

The [ideal fixture](../tests/fixtures/ideal.toml) uses 1 through 128. Its
expression `1200 * log2((n + 1) / n)` produces 128 intervals because it
calculates the successor arithmetically. Using `next(n)` instead would remove
the final coordinate. The [population fixture](../tests/fixtures/population.toml)
uses the same named-column machinery with permuted records and elapsed days.

Run the complete example with `cargo run --offline --locked --example replay`.
It loads the original chapter through a rooted host, drops that host, and
replays the captured bytes with a new threshold. It also renders the same
numeric result at zero decimal places, evaluates the generated domain, and
replays the population calculation with a changed scale.

```rust
use mathscribe::{DisplaySettings, Document};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = include_str!("../tests/fixtures/ideal.toml");
    let doc = Document::parse("ideal.toml", source)?;
    let run = doc.evaluate_generated(&[])?;
    let changed = run.replay(&[("threshold", 90.0)])?;
    let view = changed.with_display_settings(DisplaySettings::new(0)?);
    assert_eq!(run.column("interval").unwrap().rows().len(), 128);
    assert_eq!(view.replay(&[])?.provenance().identity(), view.provenance().identity());
    Ok(())
}
```

An external document is evaluated with a host resolver. Replay uses the
successful run's exact input bytes and effective parameters, applying only
the supplied overrides. A failed replay leaves the prior run intact.
`Document::data_request` returns None for generated documents. Generated input
is retained as deterministic JSON with explicit generated identity and range
provenance. It never calls a host resolver.

`DocumentEvaluation::provenance` exposes the source digest, supplied location,
input identity and kind, effective parameters, direct named dependencies,
software version, display settings and run identity. The SHA256 identity uses
length-framed values, including binary64 parameter bits, so signed zeros and
changed labels or source bytes remain distinguishable. Locations are framed
using the platform's encoded path representation. Identity reproducibility
assumes the same software and numeric/platform contract.

The default display precision is two decimal places. Settings from 0 through
15 use the existing nearest, ties-to-even binary64 formatting, retaining a
rounded negative zero's sign. `worked_latex` uses the recorded setting and
returns None for a missing row. `DocumentRow::to_latex` accepts an explicit
caller-specific precision without changing provenance. Display changes leave
numeric values, selection and source snapshots unchanged.
