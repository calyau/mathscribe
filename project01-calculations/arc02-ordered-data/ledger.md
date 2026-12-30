# Arc 02 · Acceptance

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| A01 | Ordered immutable ingestion accepted | Reconcile Slice 01 ledger, source, return and independent verification. | correctness-grade | Slice 01 | open |  |  |
| A02 | Checked current/successor series accepted | Reconcile Slice 02 ledger, source, return and independent verification. | correctness-grade | Slice 02 | open |  |  |
| A03 | Complete reproducible consumer accepted | Reconcile Slice 03 ledger, source, return and independent verification. | correctness-grade | Slice 03 | open |  |  |
| A04 | Full chapter data and ideal oracle | At final source/package load all 33 raw rows, verify all 297 nested numeric cell bits, evaluate all 32 ordered intervals and compare each to 1200*log2((n+1)/n) within 1e-9 cents. Reconcile worked pair 17 and preserved raw row 33. | serious | Project roadmap 02 | open |  |  |
| A05 | Provenance survives reordering and reuse | Run a full deterministic permutation and changed input bytes. Numeric coordinate order remains correct, original indices follow actual input positions, digests/versions distinguish inputs, and prior snapshots remain unchanged. Verify each current/next operand’s source/path/coordinate/index/value. | serious | Design lineage | open |  |  |
| A06 | Domain, exactness and failure safety | Exercise nested/missing/null/ambiguous/wrong cells, exact coordinate and numeric limits, duplicates, gaps, step overflow, zero/overflow arithmetic, terminal/empty/singleton domains and irregular successors. Validate n+1 only on licensed unit steps. Preserve all scalar contracts and non-musical use. | serious | Design data contract | open |  |  |
| A07 | Independent composition and honest bubble-up | Fresh reviewer reproduces native gates, full fixture and actual external package consumer, reconciles every child/finding and unchanged scope, then CDC completes retrospective and project P02/status bubble-up. | correctness-grade | Arc close | open |  |  |
