# Mathscribe backlog

## MATLAB / GNU Octave adaptor and converter

**Future work · Unscheduled**

Authors who develop calculations in MATLAB or GNU Octave should be able to reuse them in a publication without transcribing the mathematics by hand. For now, `mdbook-mathscribe` will use native Mathscribe TOML for both embedded definitions and shared files.

Explore importing a documented subset of MATLAB and Octave expressions into native Mathscribe documents. Keep the converter independent of mdBook so other publishing tools can use it too. Decide separately whether export to MATLAB or Octave would be useful.

A first experiment could translate this calculation of the interval in cents between consecutive harmonics.

```matlab
n = 1:128;
interval = 1200 * log2((n + 1) ./ n);
```

Compare the generated document with Mathscribe’s existing `tests/fixtures/ideal.toml` over all 128 values. Check that the first interval below 100 cents still begins at partial 17. Preserve the distinction between element-wise and matrix operations, and report unsupported constructs at their source locations.
