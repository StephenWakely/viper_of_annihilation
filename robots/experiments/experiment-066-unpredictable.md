# Experiment 66: Unpredictable When Ahead

**Date:** 2026-05-09
**Hypothesis:** Adding randomness ONLY when we have a significant length advantage will make us unpredictable when winning, forcing opponent errors.

## Theory

Previous randomness experiments failed (Ex 37, 42) because:
- Randomness caused fatal mistakes
- Even "safe" random moves led to death
- Deterministic scoring is necessary for survival

NEW APPROACH:
1. **Track relative length** - are we longer than opponent?
2. **Only randomize when ahead by +5+ length** - we can afford mistakes
3. **Small perturbation** - not fully random, just tweak scores slightly
4. **Deterministic when behind** - play safe when vulnerable

Key insight: Randomness is dangerous, but when we have a buffer (length advantage), we can afford occasional suboptimal moves that might confuse opponent.

## Implementation

Add randomness to scoring:
```rust
// If we're significantly longer than opponent
if our_length > opponent_length + 5 {
    // Add small random perturbation to scores
    score += (self.sdk.rand(0, 20) as i32) - 10;  // -10 to +9
}
```

## Expected Outcome

- Win rate: 7% → 9-10%
- Unpredictability forces opponent mistakes
- Safety maintained when vulnerable

## Risk Assessment

**Medium risk**: Randomness could cause deaths, but only when we have buffer.

## Test Plan

1. Build WASM
2. Run 100 games vs bucatini_v3
3. Record: red/tie/blue/win_rate
4. Compare to 7% baseline
