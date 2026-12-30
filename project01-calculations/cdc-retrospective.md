# Project 01 · What made the calculation trustworthy?

**30 December 2026 · Sofie (`/root`) · main `b5e3a69`, project assembly `41ccd68`.** The original test was an author changing one threshold and a reader being able to follow the consequences. The integrated package now demonstrates that edit in text, worked mathematics, tabular data and a two-panel figure. The [closing report](closing-report.md) records the independent project checks and Duncan’s decision status separately.

I inspected the five arc retrospectives and closure records, checked the presence of all 15 child analyses, and sampled the prompts and returns cited below. I examined the current public example, composition tests, extracted package and generated HTML. Past development and WebKit observations are attributed to the recorded reviews. This is a synthesis of one library on one toolchain. We have no controlled comparison of contributor performance, review methods or total effort.

## Where the reviews changed the reader’s experience

A result can survive three different mistakes. In [Arc 01](arc01-expressions/slice03-calculations/cc-prompt-iteration01.md) a standalone printed value was a literal. In [Arc 04](arc04-reusable-documents/slice01-authored-documents/cc-prompt-iteration01.md) a correctly indexed result still contained generic intermediate terms. In [Arc 05](arc05-publishing/slice03-packaged-publication/cc-prompt-iteration02.md) valid MathML lost the space before the unit when consumed by WebKit. These were distinct defects. An answer-only check would have accepted all three.

The original recommendation to trace every displayed value to its source was used in later package demonstrations. [Arc 04’s full worked forms](arc04-reusable-documents/cdc-retrospective.md) carried into [Arc 05’s native review](arc05-publishing/cdc-retrospective.md). Planning contributed to the late layout correction by proposing a comparison layout before measuring the longest equation. Giving worked forms the full desktop width, allowing local scrolling on narrow screens and inserting an explicit MathML space addressed observed problems. The project replay also checked the coordinates in the actual SVG against the source frequencies and supplied MIDI numbers. Native browser coverage remains limited to the recorded WebKit checks.

## What the counterexamples bought us

[Arc 02](arc02-ordered-data/cdc-retrospective.md) established two independent questions. Did the input survive conversion, and did the computation agree with a known series? A correct interval alone could conceal a changed input. The later examples preserved both tests. In the integrated document a permutation changes provenance while leaving the ordered intervals intact. Changing the frequency at partial 18 affects exactly the intervals starting at 17 and 18. Changing the threshold leaves both intervals intact and changes which one we select.

[Arc 03](arc03-selection-aggregation/cdc-retrospective.md) caught a weakness in our own test design. A strict comparison against 98.95 gives the same answer before and after rounding the 17th interval. At 98.953 the two procedures disagree. That witness was adopted in the packaged example and remains decisive at display precisions 0, 2 and 15. The [aggregation assignment](arc03-selection-aggregation/slice02-aggregation/cc-prompt.md) likewise used cancellation to challenge a proposed scaling algorithm before implementation. Conversely, the later reuse of the ordered bindings needed no replacement arithmetic engine. Retaining working cases alongside counterexamples helps distinguish an implementation defect from inadequate evidence.

## Process costs and follow-through

The [Arc 01 inventory correction](arc01-expressions/cdc-retrospective.md) was followed by more complete returns. In [Arc 02](arc02-ordered-data/slice01-ingestion/closing-report.md) the reviewer first misidentified which hash was truncated. Git resolved the disagreement. Four older Arc 03 planning commits preserve two textual co-author lines that Git parses as one trailer. Subsequent commits used adjacent trailers and parser checks. Retaining the original history keeps the issued assignments addressable.

Arc 04 recorded incomplete guidance intake and an overbroad heading. Arc 05 recorded a late initial intake and a test summary that missed five executed tests. Later intake records and mechanical counts improve present evidence but cannot establish earlier timing. My own first attempt to derive the Arc 01 branch from a directory name failed. Checking accepted commit ancestry directly worked. These incidents show the costs of copying facts between records. Nothing here establishes that longer prompts or more records would have prevented them.

## Recommendations for future work

- **Publisher maintainers** can carry the 98.953 case and the widest worked equation into their first real page. Check whether the reader can reach the result at narrow widths and whether selecting before display rounding still gives 18. Try an irregular successor as well. Reassess if the publisher uses a different notation engine.
- **The work-verification maintainers** could include a short published-output example in the guidance on evidence strength. A useful trial would ask whether a reviewer detects a changed SVG marker or a missing unit gap with unchanged source values. Reserve native checks for claims that depend on rendering.
- **The project-management maintainers** could illustrate retrieving accepted revisions and target counts from Git and Cargo in a closing example. Check whether a later reviewer can recover the same denominator and source without a new inventory. The benefit may be small for a single-target project.

These are proposals. No framework changes, new investigation, additional product requirements or plugin work were made by this review.
