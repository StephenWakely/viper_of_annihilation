# Experiment 52: Tick-Count Adaptive Strategy

**Date:** 2026-05-09
**Experiment Number:** 52

## Hypothesis

Adapting behavior based on game phase (early/mid/late game using tick count) would improve win rate by:
- Being more aggressive early (prioritize growth)
- Being balanced in mid-game
- Being more defensive late (prioritize survival/space)

## Implementation

Added tick counting and phase-based weight adjustments:

```rust
fn get_game_phase(&self) -> GamePhase {
    if self.tick_count < 100 {
        GamePhase::Early   // Aggressive growth
    } else if self.tick_count < 300 {
        GamePhase::Mid     // Balanced
    } else {
        GamePhase::Late    // Space/survival focused
    }
}
```

Weight adjustments by phase:
- **Early:** Food weight 80, Wall weight 40, Space weight 60
- **Mid:** Food weight 60, Wall weight 50, Space weight 100
- **Late:** Food weight 40, Wall weight 60, Space weight 150

## Results

| Run | Red Wins | Ties | Blue Wins | Win Rate |
|-----|----------|------|-----------|----------|
| 1   | 4        | 0    | 96        | 4%       |
| 2   | 4        | 0    | 96        | 4%       |
| 3   | 4        | 0    | 96        | 4%       |

**Average Win Rate: 4%** (vs 7% baseline)

## Analysis

**FAILED** - Win rate dropped from 7% to 4%.

### Root Causes

1. **Phase transitions disrupted the balanced baseline** - The carefully tuned weights in Experiment 50 were near-optimal
2. **Early aggression caused more deaths** - Higher food priority led to riskier moves
3. **Late-game defensive play was too late** - By tick 300, many games were already decided
4. **Tick thresholds may be wrong** - 100/300 may not match actual game phases

### Key Lesson

The baseline scoring weights are carefully balanced. Substantial changes to any weight disrupt this balance and cause regressions.

## Conclusion

Tick-count adaptive strategy FAILED. The 7% ceiling remains.

**Decision:** Revert to baseline (Experiment 50).

---
*Experiment 52 - Failed*
