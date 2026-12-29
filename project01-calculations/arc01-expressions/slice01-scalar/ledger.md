# Slice 01 · Public observations

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| S01 | Crate and ownership | Run doctest and integration test using a dropped input String, unchanged exact source, owned TeX and Debug on both exported types. Inspect licence, README and module visibility. | correctness-grade | Delivery | open |  |  |
| S02 | Numerical and printed agreement | Check log2(8) yields 3 with printed base 2 and argument 8. With a=1111.908652527544 and b=1177.3150438526939 assert flagship TeX and 98.95459223036794 within 1e-9. Reverse inputs for −98.95459223036794 with unchanged TeX. | serious | Contract | open |  |  |
| S03 | Grouping and arithmetic | Check 8 / (4 / 2) = 4 versus 8 / 4 / 2 = 1, distinct nested fractions and retained group. Check 2 + 3 * 4 = 14, 9 - 4 - 2 = 3 and written 2.00. | correctness-grade | Contract | open |  |  |
| S04 | Syntax and limits | Reject empty input, incomplete group, 2x, {2}, n², bare multi-letter variable, raw TeX, -2 and 2e3. Distinguish log(2,8) and log2(2,8). Test each limit at and just past its bound. | correctness-grade | Contract | open |  |  |
| S05 | Bindings and recovery | Check first missing name, duplicate name, extra finite binding, NaN, infinity and overflowing literal. Reuse after error. Compare with a non-musical data ratio. | correctness-grade | Contract | open |  |  |
| S06 | Undefined results | Exercise f / f at 0 and 3, ±0 divisors, log2(0), a negative binding to log2 and max finite times two. Assert variants and no invalid output. | serious | Contract | open |  |  |
| S07 | Usable candidate | Run all documented gates including example, doctest and Cargo package verification. Check new public usage instructions and inspect package contents. | correctness-grade | Delivery | open |  |  |
| S08 | Reviewable scope | Record readback, exact source base and candidate, commands, results, limitations, unresolved findings and owners for independent review. | correctness-grade | Handoff | open |  |  |
