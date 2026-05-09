# Experiment 75: Center-Bound Initial Direction

**Date:** 2026-05-09
**Previous Best:** 7% (Experiment 50 - Opponent Tail Following)

## Hypothesis

Instead of choosing the initial direction with the MOST space (safest), choose the direction that moves TOWARD the center of the arena.

The idea: Center positioning might give better long-term options and engagement opportunities.

## Implementation

Changed `find_safe_initial_direction()` to:
- Score each valid direction by distance to center
- Pick the direction that minimizes distance to center
- Still skip invalid (wall) positions

## Results

```
Run 1: red=6, tie=0, blue=94 (6%)
Run 2: red=6, tie=0, blue=94 (6%)
Run 3: red=6, tie=0, blue=94 (6%)
```

**Win Rate:** 6% (DROPPED from 7%)

## Analysis

Center-bound initial direction HURT performance.

### Why It Failed
1. **Initial direction doesn't matter long-term**: After a few ticks, we've moved far from spawn
2. **Safety > positioning**: Starting with maximum space is more important than center control
3. **Bucatini adapts**: Center positioning doesn't give us an advantage against bucatini

## Key Insight

**The initial direction is not a lever we can pull to gain advantage.**

The baseline "maximize initial space" approach is better than "move toward center."

## Recommendation

**Revert to baseline initial direction logic.**

The safest start is the best start.

---

*Experiment 75: FAILED - Win rate dropped to 6%*
