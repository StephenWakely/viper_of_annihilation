# Experiment 72: Leap Escape & Gap Closure

**Date:** 2026-05-09
**Previous Best:** 7% (Experiment 50 - Opponent Tail Following)

## Hypothesis

Use leap strategically in two ways:
1. **Defensive Escape**: When cornered with opponent chasing, leap to create instant distance and poison barrier
2. **Gap Closure**: When opponent eats food (their tail stops), leap to close the gap and maintain pressure

## Implementation

### Defensive Leap
- Triggered when opponent is within 10 cells AND behind us
- AND we have less than 4 cells of space ahead (tight space)
- Creates instant escape + poison barrier

### Gap Closure Leap
- Track opponent tail position between ticks
- If tail doesn't move (opponent ate food), leap to close gap
- Only when within 8 cells of their tail

## Results

```
Run 1: red=6, tie=0, blue=94 (6%)
Run 2: red=6, tie=0, blue=94 (6%)
Run 3: red=6, tie=0, blue=94 (6%)
```

**Win Rate:** 6% (DROPPED from 7%)

## Analysis

The leap strategies HURT performance instead of helping.

### Why Defensive Leap Failed
- Leap cooldown (2 ticks) means we can't escape every danger
- Leap consumes our tail (we shrink) - hurts long-term space control
- The conditions for triggering were too broad - leaped when we didn't need to

### Why Gap Closure Failed
- Opponent tail stopping doesn't always mean they ate food (could be wall)
- Leaping to close gap shrinks us at the worst time
- The "pressure" we maintain isn't worth the length loss

## Key Insight

**Leap is fundamentally a LOSING move in this game.**

Every experiment with leap has failed or been neutral:
- Ex 11: Leap strategy - 5%
- Ex 25: Leap-first - 0% (catastrophic)
- Ex 33: Leap warfare - 4%
- Ex 49: Adaptive leap - 4%
- Ex 54: Leap traps - 6%
- Ex 64: Strategic leap - 7% (neutral)
- Ex 71: Predictive poison - 6%
- Ex 72: Leap escape - 6%

**Conclusion:** The length loss from leap outweighs any tactical benefit.

## Recommendation

**DO NOT USE LEAP.** Focus on strategies that preserve and grow length.

The only successful strategy (Ex 50 - tail following) doesn't use leap at all.

---

*Experiment 72: FAILED - Win rate dropped to 6%*
