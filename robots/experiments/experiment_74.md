# Experiment 74: Space Manipulation

**Date:** 2026-05-09
**Previous Best:** 7% (Experiment 50 - Opponent Tail Following)

## Hypothesis

Instead of just following the opponent's tail, actively try to REDUCE their accessible space by:
1. Positioning ourselves between opponent and walls (blocking their safe spaces)
2. Controlling the center (forcing them to edges)
3. Systematically constraining their movement options

The idea: Bucatini plays optimally. But what if we make optimal play HARDER by reducing their space?

## Implementation

### Wall Blocking Bonus
- When opponent is within 12 cells
- Calculate wall distance for both positions
- If we're closer to wall than opponent, we're blocking them
- Bonus: (their_wall_dist - our_wall_dist) * 15

### Center Control Bonus
- Bonus of 30 points if we're closer to center than opponent
- Forces opponent toward edges where they're more vulnerable

## Results

```
Run 1: red=6, tie=0, blue=94 (6%)
Run 2: red=6, tie=0, blue=94 (6%)
Run 3: red=6, tie=0, blue=94 (6%)
```

**Win Rate:** 6% (DROPPED from 7%)

## Analysis

Space manipulation HURT performance.

### Why It Failed
1. **Wall blocking backfires**: Getting closer to walls to block opponent puts US at risk
2. **Center control is dangerous**: Center has no wall protection - bucatini exploits this
3. **Conflicts with tail following**: The space manipulation bonuses override the safe tail-following behavior
4. **Bucatini doesn't get trapped**: They find alternative paths easily

### What Went Wrong
- We sacrificed our safety to "block" opponent
- Bucatini doesn't care about center - they play optimally
- The bonuses disrupted the delicate balance of Experiment 50's baseline

## Key Insight

**Trying to constrain opponent's space makes US more vulnerable.**

The game rewards survival and food collection, not space denial. Bucatini is better at finding food and avoiding danger than we are - trying to play a "space control" game plays to THEIR strengths, not ours.

## Recommendation

**Abandon space manipulation. Return to pure tail following.**

The Experiment 50 baseline (simple tail following without modifications) is the best we can do.

---

*Experiment 74: FAILED - Win rate dropped to 6%*
