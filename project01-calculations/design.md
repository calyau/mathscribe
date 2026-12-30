# Design for a reusable calculation

Project 01 · design proposal · [motivation and worked example](../artifacts/mathscribe-proposal.md) · [roadmap](project-plan.md)

## What belongs together

An expression has structure. A calculation gives that structure names, inputs, a domain, dependencies and a requested result. An evaluation records what happened on particular inputs. Keep these lifetimes distinct so an author can change a parameter and compare the two outcomes without mutating either. Start with a synchronous Rust library in one crate. Add modules behind the public API as capabilities land.

```text
authored source → parsed form → validated meaning → evaluation over a domain
                      ↓                 ↓                     ↓
                 original text      notation             values and rows
                                        ↘                  ↙
                                       worked example
```

1. **Read.** Rust callers supply expressions or typed specifications. A versioned TOML front end will map the same concepts. Retain the original text, literal spelling, explicit groups and location information for diagnostics. A parser dependency is an implementation detail. Discarding the authored form in favour of a simplified symbolic expression would prevent the author from showing a chosen intermediate step.
2. **Bind.** Build one validated expression per definition. Resolve names to fields, parameters, derived values or supported functions. Compile operations with arity and type, including the distinction between scalar, column and predicate. Validate all dependencies, report a cycle by name and reject shadowing. Presentation symbols are metadata. They cannot redirect a binding. Keep the original grouping associated with corresponding semantic nodes. Both evaluation and printing consume this correspondence.
3. **Evaluate.** Operate only on supplied data, finite numbers and bounded ranges. No embedded shell, dynamic evaluation, network or arbitrary callbacks in the author language. Reuse derived values within one immutable run. Optimisation may never change evaluation order, validity or the mathematical statement. Keep raw numeric results separate from rendered decimals.
4. **Explain.** The notation visitor maps the same operations to fractions, logarithm bases, indices, predicates and selections. A substitution visitor uses actual bound operands at the selected coordinate. Retain structural grouping and use an approximation sign for rounded values. LaTeX is a generated output. A MathML adapter consumes the approved subset and must pass structural checks. Do not splice source strings into markup. Renderers own final escaping for their destination.
5. **Refer.** Resolve an expression or selected row to structured outputs carrying quantity, optional unit label, original row coordinates and input lineage. Expose the numeric series, formatted cells, names, result and explanation independently. A caller never has to extract data by parsing TeX. Filtering the presentation cannot change which row was used.

## Data and selection contract

The [example](../artifacts/chapter65/calculations/harmonics.toml) is a target for integration. Keep file access in a host-supplied resolver, which can enforce a book root, reject path escapes and supply immutable bytes. The calculation identifies its own base location. File identity includes contents, not just a path. Each input version is explicit.

- `records` identifies an array. Resolve dotted names by object descent. Retain original row positions. Missing fields, nulls in required cells, ambiguous paths and wrong types are errors with source, field and coordinate. Avoid numeric coercion of strings. Keep ordered integer keys exactly representable.
- Sort by unique ascending coordinate before deriving neighbours. Reject duplicates. Validate declared step, including overflow. An irregular but permitted sequence can use “successor” notation. Only assert $n+1$ for unit steps established on the applicable domain.
- `next(x)` reads the following row of the ordered input. A final row has no successor. A pair expression then has a smaller domain while the original column remains intact. A gap within a declared consecutive sequence is a data error. The complete run fails on an invalid required operation. Never use sentinel zero or silently skip invalid data.
- Evaluate definitions in dependency order. For each selection take the first true predicate over its valid domain, strictly before any viewport, rounding or table slicing. Return a match carrying its coordinate and relevant rows or an explicit empty outcome. Treat an absent referenced match as a publication diagnostic. For an ordered integer key, the minimum of the satisfying set is a licensed representation when nonempty.
- Finite generated integer ranges are inclusive with a positive step and a checked count. Define caps before allocation. The first aggregate family is count, minimum, maximum and mean over explicitly selected finite values. Count on an empty set is zero. The other reductions have an explicit empty result. Keep the first matching coordinate for tied extrema and distinguish value from coordinate.
- Display precision belongs to a view. State decimal rounding policy and unit labels in exported examples. Track source digest, schema, calculation and dependency identifiers, effective parameters, software version and display settings. Use the same values across projections. Separate processes may independently reproduce a run. No shared mutable global registry.

## Ownership by repository

| Owner | Makes decisions about | Receives from the others |
|---|---|---|
| mathscribe | Meaning, validation, numeric results, trace, substitution, mathematical notation, typed references | Data and specifications supplied by a caller |
| mdbook-mathscribe | Markdown ranges, chapter references, document layout, tables, accessible editions | Equations, explanations, cells and diagnostics |
| mdbook-plotters | Chart grammar, axes, panel layout, viewports, themes, assets and annotations | Coordinates, selections, symbols, results and mathematical labels |
| Domain producer such as mt | Models, tuning, physical and rounded quantities, spelling | No dependency on any publishing tool |

The sibling plugins depend independently on the library. Keep mdBook, Plotters and music types out of its public API and dependency graph. Local rendering supports offline books. A plugin can cache by full input identity and library version. Avoid cross-plugin mutable state and silent fallback to old results.

## Choices to revisit at the owning arc

The [expression lab](../artifacts/oth-expression-lab.zip) supports trying eqn-parser behind an adapter. Its grouped nodes are useful. Its public AST lacks spans on each node. Preserve offsets at the lexical boundary where the diagnostic needs them. A dependency that normalises away a required distinction cannot determine product semantics. Decide additional Unicode spellings and normalisation using explicit collision cases before expanding beyond ASCII. Evaluate MathML fidelity against the actual notation subset when adding that output. Set limits and diagnostics for JSON, generated domains and dependency depth before exposing those features.

Keep a second, non-musical integration example throughout. No proof system, unrestricted programming language, chart engine, music definitions, whole-book orchestration or general symbolic simplifier in this project. User-facing prose, accessibility review and target-reader compatibility remain responsibilities of publishers.

## Arc 02 representation and future authoring

Arc 02 uses typed Rust current/next field bindings around the accepted scalar calculation. A binding associates a scalar input slot with an object-descent path and an ordered row offset. This reuses the validated arithmetic tree and preserves the established scalar grammar. Lineage records the source identity, source row position, coordinate, field and actual operand. The Arc 04 declarative frontend will map author-style `next(frequency_hz)` to the same next-field binding, with the original author form retained alongside the scalar-slot representation. This frontend path remains planned work and does not require a second numeric evaluator.

Input source identity includes explicit source/version/schema labels and a SHA-256 digest of exact supplied bytes. The schema label is host-declared identity metadata at this stage. It does not silently validate an external schema. Bounded JSON ingestion preserves numeric lexemes until checked binary64 conversion, with bit-level witnesses across the chapter fixture’s nested numeric cells. Sorting changes ordered position without overwriting original position. Only a declared and validated unit-step domain licenses n+1 notation. Irregular neighbours use successor notation.
