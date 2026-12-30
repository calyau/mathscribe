# Arc 01 · Acceptance

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
|---|---|---|---|---|---|---|---|
| A01 | Expression delivered | Check slice 01 ledger, return, independent verification and accepted revision. | correctness-grade | Arc slice 01 | done | Reproduced at afdc309, [slice review](slice01-scalar/cdc-verification.md). | Accepted local candidate. |
| A02 | Worked substitution delivered | Check slice 02 ledger, return, independent verification and accepted revision. | correctness-grade | Arc slice 02 | done | Reproduced at bf4c242, [slice review](slice02-substitution/cdc-verification.md). | Accepted local candidate. |
| A03 | Named calculation delivered | Check slice 03 ledger, return, independent verification and accepted revision. | correctness-grade | Arc slice 03 | done | Reproduced at 4a9875d, [slice review](slice03-calculations/cdc-verification.md). | Accepted local candidate after iteration 01. |
| A04 | End-to-end calculation | Run a packaged example through naming, evaluation and worked display at two inputs. Verify original trace, units and base, 98.95 cents then a different result. | serious | Composition | done | Independently reconciled at 4a9875d, [fresh composition review](cdc-verification.md). | Local candidate accepted. |
| A05 | Readable failure and separation | Exercise zero and unsupported syntax through public API. Check no spurious result, distinct display symbols and names, non-musical example. | correctness-grade | Design | done | Independently reproduced at 4a9875d, [fresh composition review](cdc-verification.md). | Local candidate accepted. |
| A06 | Independent composition | Reconcile every slice finding and remaining owner, review integration state and record separate reproduction. | correctness-grade | Arc close | done | Independently reconciled at 4a9875d, [fresh composition review](cdc-verification.md). | Local candidate accepted. |
