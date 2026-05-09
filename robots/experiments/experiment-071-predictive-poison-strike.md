# Experiment 71: Predictive Poison Strike

**Date:** 2026-05-09
**Hypothesis:** Using leap OFFENSIVELY to place poison directly in opponent's path will improve win rate.

## Theory

Previous leap experiments (Ex 11, 25, 33, 54, 64, 70) used leap REACTIVELY:
- "Leap when opponent is close"
- "Leap when trapped"
- "Leap for poison moat"

NEW APPROACH: Use leap PROACTIVELY:
1. Track opponent velocity (movement direction)
2. Predict where opponent will be in 1-2 ticks
3. Position our tail in their predicted path
4. Leap to place poison directly in their way

Key insight: Poison is PERMANENT damage. Even occasional hits accumulate advantage.

## Implementation

### Opponent Tracker
- Track opponent head position each tick
- Calculate velocity (direction of movement)
- Predict future position: `head + velocity * ticks_ahead`
- Reliability check: need 2+ ticks of data

### Leap Conditions
- Leap cooldown: once every 2 ticks
- Opponent within 8 cells
- Prediction is reliable
- Opponent moving toward us

### Scoring Bonus
- Bonus for moves that position us for poison strike
- Bonus for being on opponent's predicted path
- Optimal distance: 4-7 cells

## Results

**Win Rate: 6%** (DOWN from 7% baseline)

| red | tie | blue | win_rate |
|-----|-----|------|----------|
| 6   | 0   | 94   | 6%       |

Confirmed across 3 runs of 100 games each.

## Analysis

The predictive poison strike strategy FAILED to improve win rate. Possible reasons:

1. **Prediction Inaccuracy**: Bucatini changes direction frequently, making prediction unreliable
2. **Leap Timing Wrong**: Leaping when predicted might not align with actual opponent position
3. **Leap Cost**: Losing length from leap hurts our space control
4. **Poison Avoidance**: Bucatini may simply avoid poison cells
5. **Scoring Changes Hurt**: Adding prediction logic disrupted the balanced baseline scoring

### What Went Wrong

The fundamental issue: **prediction is too unreliable**. Bucatini's movement is not predictable enough for our simple velocity-based model to work.

Additionally, the leap itself has costs:
- We lose 1 length per leap
- Poison placement is at OLD tail position, not where we aim
- The timing window is narrow (must leap exactly when opponent arrives)

## Conclusion

**FAILED** - Win rate dropped to 6%.

The 7% ceiling from Experiment 50 remains unbroken. Predictive strategies are too unreliable in this environment.

## Key Learnings

1. **Simple beats complex**: The baseline tail-following (Ex 50) works because it's simple and reliable
2. **Prediction is hard**: Opponent movement is too unpredictable for simple models
3. **Leap has costs**: Every leap shrinks us, which can be detrimental long-term
4. **Baseline is robust**: Adding complexity to the scoring function tends to break the balance

## Next Steps

To beat bucatini, we need:
1. A fundamentally different approach (not prediction-based)
2. Better understanding of bucatini's actual strategy
3. Possibly accepting that 7% is the best achievable within WASM constraints

---

*Experiment 71: FAILED - 6% win rate*
*Best win rate remains: 7% (Experiment 50)*
