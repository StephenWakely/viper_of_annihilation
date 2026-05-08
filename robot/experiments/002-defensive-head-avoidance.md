# Experiment 002: Defensive Head Avoidance

**Date:** 2026-05-08  
**Goal:** Increase win rate from 6% by avoiding head-to-head collisions  
**Hypothesis:** Bucatini wins most head-to-head collisions. Avoiding them entirely will increase our win rate.

## Strategy

Instead of just avoiding opponent head when directly in path, we will:
1. Add heavy penalty when opponent head is within 5 cells
2. Prioritize moves that increase distance from opponent head
3. Let bucatini chase us - they may make mistakes

## Implementation

Changes to `score_move()`:
- Add opponent head distance penalty when within 5 cells
- Weight: -200 per cell distance (very strong avoidance)

## Expected Outcome

- Win rate: 8-10%
- Head-to-head collisions: Should drop significantly
- May starve more if too defensive

## Results

**Build:** ✅ Success  
**Benchmark:** 100 games vs bucatini_v3

```
red: 6
tie: 0
blue: 94
win_rate: 6%
```

## Decision

[X] Revert - Win rate unchanged (6% -> 6%)

## Analysis

Defensive head avoidance did NOT improve win rate. Possible reasons:

1. **Too defensive** - We starve while avoiding opponent
2. **Bucatini doesn't chase** - They ignore us and focus on food
3. **Wrong problem** - Head-to-head isn't the main issue

## Lessons Learned

- Simple avoidance strategies don't work against competent opponents
- Need to understand opponent behavior first
- May need to be MORE aggressive, not less

## Next Steps

Try different strategies:
1. Understand bucatini's behavior patterns
2. Try to cut off opponent escape routes
3. Focus on growing faster (more food = longer snake = advantage)
