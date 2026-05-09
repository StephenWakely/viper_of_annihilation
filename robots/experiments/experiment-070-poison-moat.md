# Experiment 70: Poison Moat

**Date:** 2026-05-09
**Hypothesis:** Using leap strategically to create poison barriers will trap bucatini and force errors.

## Theory

Leap mechanics:
- Consumes tail, leaves poison where tail WAS
- Can leap once every 2 ticks
- Must move before leaping

NEW APPROACH:
1. **Leap when opponent is close** - poison lands between us
2. **Leap in circles** - create poison "moat" around ourselves
3. **Leap to cut off** - position poison to block opponent's path

Key insight: Poison is PERMANENT damage. Even if it only blocks 1-2 cells, it reduces opponent's space.

## Implementation

Leap when:
- Opponent is within 6 cells
- We have length >= 15 (can afford to lose 1)

```rust
if dist_to_opponent <= 6 && our_length >= 15 {
    self.sdk.leap();
}
```

## Results

**Win Rate: 7%** (same as baseline)

| red | tie | blue | win_rate |
|-----|-----|------|----------|
| 7   | 0   | 93   | 7%       |

## Analysis

The poison moat strategy did NOT improve win rate. Possible reasons:

1. **Leap opportunities rare** - Opponent rarely gets within 6 cells
2. **Poison not constraining enough** - Bucatini easily navigates around poison
3. **Length loss hurts** - Losing length reduces our space control
4. **Timing wrong** - May need to leap at different distances

## Conclusion

**FAILED** - No improvement over baseline. The 7% ceiling remains.

This was Experiment 70 - the final experiment in this series. After 70 exhaustive attempts, the best achievable win rate is 7% (from Experiment 50's simple tail-following strategy).
