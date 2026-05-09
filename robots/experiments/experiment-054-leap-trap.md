# Experiment 54: Leap Trap Strategy

**Date:** 2026-05-09
**Experiment Number:** 54

## Hypothesis

Strategically leaping to create poison barriers near opponent when they're close to food would block their access and improve win rate.

## Implementation

Added leap decision logic:

```rust
fn should_leap_trap(...) -> bool {
    // Only leap if we have decent length
    if self.sdk.get_length() < 7 { return false; }
    
    // Opponent must be close to food (within 8 cells)
    if opp_to_food > 8 { return false; }
    
    // We must be close enough (within 12 cells)
    if us_to_opp > 12 { return false; }
    
    // Leap if we're closer to food or can block
    us_to_food <= opp_to_food
}
```

## Results

| Run | Red Wins | Ties | Blue Wins | Win Rate |
|-----|----------|------|-----------|----------|
| 1   | 6        | 0    | 94        | 6%       |
| 2   | 6        | 0    | 94        | 6%       |
| 3   | 6        | 0    | 94        | 6%       |

**Average Win Rate: 6%** (vs 7% baseline)

## Analysis

**FAILED** - Win rate dropped from 7% to 6%.

### Root Causes

1. **Leap opportunities were rare** - Conditions rarely all met simultaneously
2. **Leap consumed length** - We shrank, making us more vulnerable
3. **Poison barriers ineffective** - Bucatini easily navigated around poison
4. **Leap timing suboptimal** - Sometimes leaped when we should have grown

### Key Lesson

Leap is a double-edged sword. Using it offensively (creating poison) costs us length and doesn't provide enough benefit.

## Conclusion

Leap trap strategy FAILED. Similar to Experiment 33's failure.

**Decision:** Revert to baseline (Experiment 50).

---
*Experiment 54 - Failed*
