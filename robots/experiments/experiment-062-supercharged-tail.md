# Experiment 62: Super-Charged Tail Following

**Date:** 2026-05-09
**Hypothesis:** Making tail-following more aggressive (higher weight, larger range) while maintaining safety will break the 7% ceiling.

## Theory

Experiment 50's tail-following works but is too conservative:
- Weight: 5
- Range: 15
- Max bonus: 75

What if we increase:
- Weight: 5 → 10 (double)
- Range: 15 → 25 (larger engagement)
- Max bonus: 75 → 250 (much stronger pull)

This creates stronger opponent engagement without sacrificing safety.

## Implementation

Modify tail-following scoring:
```rust
if dist_to_tail < 25 {
    let bonus = (25 - dist_to_tail) as i32 * 10;
    score += bonus;
}
```

## Expected Outcome

- Win rate: 7% → 10-12%
- Stronger engagement forces more opponent errors
- Safety scoring still prevents deaths

## Risk Assessment

**Medium-High risk**: Stronger pull might cause risky moves, but safety scoring remains.

## Test Plan

1. Build WASM
2. Run 100 games vs bucatini_v3
3. Record: red/tie/blue/win_rate
4. Compare to 7% baseline
