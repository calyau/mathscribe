# Mathscribe

**A Rust library for writing mathematics that can be evaluated, typeset and published from a single source.**

*Write the mathematics once. Compute it. Show your work.*

Founding proposal · 29 December 2026 · [Project 01](../project01-calculations/project-plan.md) · [Technical design](../project01-calculations/design.md)

## A question at the piano

How far up the harmonic series can we go before we lose the distinction between adjacent notes?

For a composer at a piano, there are at least two useful questions hiding in that sentence. When does the interval between adjacent partials first become smaller than a semitone? And when do two adjacent partials first fall on the same key if we play their nearest equivalents on the piano?

![Above, the first interval below 100 cents is between partials 17 and 18. Below, the first repeated key is F sharp 6 at partials 22 and 23.](thresholds.png)

*An early hand-programmed figure for Open Tone Harmony. The curves and labels illustrate what the proposed tools should produce. The figure predates the library.*

In this C2 example the first answer is **17 and 18**. Those partials still round to different keys, C♯6 and D6. The second answer is **22 and 23**, both nearest to F♯6. An interval narrower than a key spacing can still straddle a rounding boundary. Neither observation establishes a limit on what a person can hear.

There is a lovely moment here for the writer. The figure has helped us ask a better question. Now change just one thing. Try a threshold of **90 cents**. How many places in the chapter have to change? How confident are we that we found them all? And if our tools change the second answer too, how will we know they made a mistake?

That is the problem Mathscribe should solve.

## Where the idea came from

Open Tone Harmony is a composition book in two parts. Part I invites an experienced musician to compose through an imagined musical history. Part II develops the mathematical arguments. A short sidebar may show just enough of a calculation to connect a musical exercise to a later investigation. An interested reader can follow it. Another can stay at the keyboard. Neither needs to be told how the music ought to feel.

The book is being written experimentally. We propose a rule, try it at an instrument, inspect it with software and revise the account. A change to the question is a normal part of authorship. During the harmonic series chapter, a single question needed at least seven representations.

| What the reader or author encounters | What can go wrong when maintained separately |
|---|---|
| A dataset from a domain tool | The author uses a rounded pitch in place of a physical frequency. |
| Code that transforms rows | A pair is associated with its upper member. |
| A displayed equation | The base of a logarithm changes between the code and the page. |
| A worked numerical example | A substitution still uses yesterday's selected row. |
| A table | A comparison accidentally uses values rounded for display. |
| A figure | Cropping the plot changes the apparent first occurrence. |
| A sentence or caption | A plausible number survives a parameter change. |

The music tools suggest a way forward. The Fermata workflow can derive engraved music, exchange files and playback material from one score. A scientific author needs a similar relationship between a calculation and the several ways a reader can encounter it.

The need surfaced while designing a Plotters preprocessor for mdBook. A simple chart of two fields is straightforward. As soon as the author asks to plot a derived quantity, typeset its definition and annotate the first point satisfying a condition, the figure writer has become responsible for mathematical meaning. A second preprocessor that publishes the worked example would have to make the same decisions. Those decisions belong together in a reusable Rust library.

## What someone would use it for

**Mathscribe helps authors communicate how they arrived at a result.** Its unit of work is a named *calculation*. An expression gives a rule. A calculation adds what the names mean, which data and parameters the rule uses, the order and domain on which it operates, how to select a result, and how to present it.

A Rust application can request numerical values, mathematical notation, substitutions, or a particular result with its input coordinates. A writer can use a small declarative file to ask for the same things. A document system decides where to put them. The author's explanation remains theirs.

Imagine an ecologist plotting successive population measurements. The expression `log2(next(count) / count)` gives the number of doublings over each observed interval. A rate per day also requires the elapsed time. A useful system exposes both observations and their dates, and lets the author show the denominator that makes the latter interpretation valid. This is the same publishing problem as the piano example. It needs no musical vocabulary.

For a README, a crate listing or a conference demonstration, lead with **reproducible mathematical publishing in Rust**. “Mathscribe” tells an author that mathematics and writing meet here. Show the threshold edit before introducing the architecture. A maintainer of another document generator should be able to recognise a library they can embed.

## One document, several readings

The example uses [the original JSON](chapter65/data/c2.json) and a [proposed calculation file](chapter65/calculations/harmonics.toml). The TOML is a design specimen. The fixture and earlier Rust experiment are real.

From a chapter directory with a `data/` directory, reproduce the input using `mt` 0.9.0.

```sh
mt harmonics C2 --max-partial 33 --format json > data/c2.json
```

The file records C2 at 65.40639132514966 Hz, A4 at 440 Hz and twelve-tone equal temperament. It supplies both `frequency_hz` for a partial and `note.frequency_hz` for its nearest note. Use the former for the acoustic interval and the supplied `midi.number` for the keyboard comparison. Music theory, tuning and pitch spelling remain with the data producer.

```toml
# Proposed Mathscribe document. Interpret source relative to this file.
schema = 1
id = "harmonics"

[data]
source = "../data/c2.json"
records = "series"
order-by = "partial"
step = 1

[parameters]
threshold = 100

[symbols]
partial = "n"
frequency_hz = "f"
"midi.number" = "m"
threshold = "τ"
interval = "I"

[derive.interval]
expression = "1200 * log2(next(frequency_hz) / frequency_hz)"
description = "Interval to the next partial"
unit = "cents"

[select.first-below]
first = "interval < threshold"
symbol = "n_s"

[select.first-repeated-key]
first = "midi.number == next(midi.number)"
symbol = "n_r"
```

A chapter refers to `calculations/harmonics.toml` relative to itself. The calculation resolves `../data/c2.json` relative to its own directory. This small distinction lets a different chapter reuse the calculation without changing the data it sees.

### The definition

For adjacent measured frequencies, the interval in cents is

$$
I_n = 1200\log_2\!\left(\frac{f_{n+1}}{f_n}\right).
$$

The index comes from `partial`. The successor is the next record in validated order. Writing $n+1$ is justified here because the coordinates are consecutive. If partial 18 were missing, the record after 17 could be 19. A truthful authoring tool must detect the broken assumption.

### Two operations worth typesetting

Let $D$ be the lower indices of valid pairs, here $\{1,\ldots,32\}$. Let $m_n$ be the nearest MIDI note number. The selections themselves make mathematical statements.

$$
n_s = \min\{n\in D\mid I_n < \tau\},
\qquad
n_r = \min\{n\in D\mid m_n=m_{n+1}\}.
$$

The minimum denotes the first match because we have established increasing order. If the set is empty, the author needs an explicit “no match” outcome. A renderer must never invent a minimum. These conditions explain why the annotation belongs where it does. They are as important as the equation for the curve.

### What the reader can check

For $\tau=100$ the first worked example could show

$$
I_{17}=1200\log_2\!\left(\frac{f_{18}}{f_{17}}\right)
\approx 1200\log_2\!\left(\frac{1177.315044}{1111.908653}\right)
\approx 98.95\ \text{cents}.
$$

Only the displayed operands have been rounded. The calculation uses the source values at full available precision. The previous pair is about 104.96 cents. In the ideal harmonic series $f_n=n f_1$, so the ratio reduces to $(n+1)/n$. That gives us an independent numerical check on all 32 intervals. It also makes a useful second lesson. The writer may deliberately want the first form on one page and the reduced one on another.

| Lower partial | Nearest keys | Interval in cents | Observation |
|---:|---|---:|---|
| 16 | C6 → C♯6 | 104.96 | Above 100 |
| 17 | C♯6 → D6 | 98.95 | First below 100 |
| 18 | D6 → D♯6 | 93.60 | Still above 90 |
| 19 | D♯6 → E6 | 88.80 | First below 90 |
| 22 | F♯6 → F♯6 | 76.96 | First repeated key |

### The edit that should sell the library

Change `threshold = 100` to `threshold = 90`. The selected row, substitution, result in prose, annotation and horizontal reference move together. The interval series, its symbolic definition, every unfiltered table value and the repeated key stay the same. A literal phrase such as “one semitone” would now mislead. Use a parameterised label like `{threshold} cents` when the value is allowed to vary. Mathscribe cannot police an author's free prose.

At a display range of 14–24 the interval at 24 still uses partial 25. Zooming to 20–24 must leave the first result at 17 or 19, even though its mark is now off the page. The viewport belongs to the drawing. The search domain belongs to the calculation.

## Where the Rust ecosystem helps

There is a substantial history of computational authorship. [Quarto](https://quarto.org/docs/computations/inline-code.html) brings computed values into prose. [handcalcs](https://github.com/connorferster/handcalcs) and [Handcalcs.jl](https://github.com/co1emi11er2/Handcalcs.jl) show the pedagogical value of turning executable calculations into readable mathematical work. [Zero-Calc](https://typst.app/universe/package/zero-calc/) brings equations, units and uncertainty into Typst. [Graphcal](https://github.com/graphcal-lang/graphcal) connects an engineering calculation language to self-contained HTML reports. [Strix](https://github.com/nabre/strix) illustrates another approach with live equations in a Rust engineering editor.

The opportunity we see is narrower. Someone building a publisher in Rust should be able to ask one embedded library for the numeric series, the mathematical description of how a row was chosen, the actual substitution at that row, and structured values for the rest of the document. That combination is our design goal. Our comparison establishes useful precedents and specific integration risks. It cannot establish that nobody else has done this.

### What the experiments established

The [expression lab](oth-expression-lab.zip) contains the original Rust programs, lockfiles, inputs, outputs and reproduction guide. The observations below concern those versions and configurations. They are deliberately small examples of what can go wrong at a boundary between tools.

| Candidate | Observation in the trial | Consequence for our design |
|---|---|---|
| [eqn-parser](https://docs.rs/eqn-parser/0.3.0/eqn_parser/) and [eqn-core](https://docs.rs/eqn-core/0.3.0/eqn_core/) 0.3.0 | A configurable grammar retained calls and field access. Custom printing handled indexed names and base two. | Strong candidates behind private adapters. The application must still supply binding, validation, selection and evaluation. |
| [math-core](https://github.com/tmke8/math-core) 0.7.0 | Converted the trial's LaTeX into MathML. | Check the resulting structure and the rendered edition separately. |
| mathlex 0.4.2 and mathlex-eval 0.2.2 | In this pairing `log(2, 8)` evaluated to 3 and printed as $\log_8 2$, which is one third. | Check base and argument on both paths. A successful parse and a plausible answer can coexist with a false equation. |
| arael-sym 0.11.0 | Handled the ideal formula. Simplification could erase an intermediate form. | Preserve source structure and domain restrictions, including the failure of $f/f$ at zero. |
| SymbAnaFis 0.9.1 and Symplex 0.60.1 | An unregistered `next` could mean multiplication. Change of base worked where `log2` failed. | Resolve functions and arity explicitly. Preserve an author's chosen logarithm. |
| MathHook 0.2.0 and cas-parser 0.2.0 | One default parse interpreted `log2(8)` as multiplication. The other trial lost a field separator in displayed output. | Exercise dotted names and function names through to the final page. |

The small successful program in `oth-expression-lab/proof` parsed the two inner expressions, bound the fields and walked all 32 pairs. It checked the ideal formula to within $10^{-9}$ cents and generated LaTeX and MathML. The trial knew its fields in advance. Its author supplied the outer names and minimum template. Generalising those responsibilities is real engineering work.

To replay the evidence from the proposal directory, extract the archive into a fresh temporary directory. The first Cargo run needs cached dependencies or registry access.

```sh
lab=$(mktemp -d)
unzip -q oth-expression-lab.zip -d "$lab"
cd "$lab/oth-expression-lab"
cargo run --locked --manifest-path proof/Cargo.toml
```

Read `proof/results` for the original output and `README.md` for the comparison programs. The SHA-256 of the chapter JSON is `b259211e8547f9c5cd3678e5cca6e6947ee66745dc82aad1cea5b5ca4d3596a5`. On 29 December 2026 we regenerated the fixture with `mt` 0.9.0 and replayed the proof and figure from fresh copies, offline with cached dependencies. The input, proof output, SVG and PNG each matched the saved files byte for byte on the original host. These checks cover the trials only. The proposed document syntax still awaits implementation.

The [original figure program](figure/src/main.rs) uses Plotters and resvg with host fonts. To regenerate it in a scratch directory containing a copy of the fixture as `c2.json`, run `cargo run --locked --manifest-path /absolute/path/to/figure/Cargo.toml`. Its annotations include literal text. Use the program as a specimen for review, never as a production dependency.

## What Mathscribe should own

1. **Authored mathematics.** Keep the original spelling, explicit grouping, order and locations with a stable identity for each expression. Accept a modest ASCII grammar first. Add unambiguous mathematical input such as × and ÷ deliberately. State how superscripts, subscripts and identifiers interact before accepting `n²`. Produce LaTeX as output.
2. **Meaning.** Resolve fields, parameters, symbols, units, index rules, types, domains and dependencies once. Numeric optimisations must preserve definedness and the displayed reasoning. Keep assumptions inspectable. A unit label by itself confers no dimensional guarantee.
3. **Results.** Return a coherent evaluation with raw values, original row identities, valid neighbours, selected rows and provenance. Define explicit policies for empty matches, ties, invalid domains, missing data and final rows. Selection and aggregation should have mathematical representations wherever the asserted notation is justified.
4. **Explanation.** Provide a symbolic form, a substitution using a specific input, and an appropriately rounded result. Expose structured cells, symbols and references so a chart, a table and inline prose can share them without scraping printed equations.
5. **Reproduction.** Record the specification, inputs, versions, execution parameters and formatting settings. A changed source must invalidate dependent results. A changed viewing range must leave them alone. Record numerical tolerances when comparing runs.

The library should accept data directly from Rust and via declarative documents. The caller controls access to files and supplies data. Keep mathematical evaluation deterministic within a stated numeric contract, bounded and free of arbitrary program execution. Make it usable without a web service, browser, music library, chart backend or book generator.

## How authors encounter it

| Author's task | Author writes | Responsible component |
|---|---|---|
| Draw two existing columns | A small `plotters` fence with a source and x/y fields | [mdbook-plotters](https://github.com/calyau/mdbook-plotters) |
| Explain a curve | A local derivation and a request for its equation | Mathscribe returns the values and notation. Plotters draws the result. |
| Reuse a result across chapters | A named TOML file and small references | Each plugin resolves the same file using the same core library. |
| Publish the derivation | A `mathscribe` fence selecting equation, worked example or table | [mdbook-mathscribe](https://github.com/calyau/mdbook-mathscribe) |
| Build a report in another tool | An ordinary Rust call and a data provider | [Mathscribe](https://github.com/calyau/mathscribe) alone |

For example, these three excerpts could be separated by a hundred pages of the book.

````markdown
The first pair below {{#mathscribe calculations/harmonics.toml threshold}} cents
starts at partial {{#mathscribe calculations/harmonics.toml first-below.partial}}.

```mathscribe
calculation = "calculations/harmonics.toml"
expression = "interval"
display = "worked-example"
at = "first-below"
precision = 2
```

```plotters
calculation = "calculations/harmonics.toml"
type = "line"
[x]
field = "partial"
[y]
field = "interval"
[equation]
expression = "interval"
```
````

The full two-panel fence is in `mdbook-plotters` under `project01-scientific-figures/project-plan.md` on its planning branch. The worked examples and table views are in `mdbook-mathscribe` under `project01-mathematical-publishing/project-plan.md` on its planning branch. Both plugins must remain useful on their own. Sharing a file and a semantic contract avoids assuming that separate preprocessor processes share memory. A future chapter-local shorthand such as `@harmonics` needs a clear lookup and lifecycle rule.

## The limits that make this feasible

Begin with external records, derived series, named selections, simple filters and reductions. Support the useful subset of generated mathematics where the author gives a finite domain, for instance $n=1,\ldots,128$. Leave general computer algebra, proof checking, unrestricted scripting, a general graph layout engine, automatic prose rewriting and a full physical units system to other work. Richer typography, CSV, uncertainty and user-defined functions are separate decisions. A coherent calculation can still embody a poor model. Its assumptions should be easier to see and challenge.

The strongest reason to build this as a library is that a chart and a paragraph can disagree even if both are beautifully rendered. Success is an author editing one idea, a reader seeing exactly how its consequences follow, and a second publisher being able to reproduce the explanation without inheriting the first publisher’s software stack.

[Continue to the project roadmap](../project01-calculations/project-plan.md) · [Inspect the example](chapter65/calculations/harmonics.toml) · [See the original SVG](thresholds.svg)
