# Experiment 76: Opponent Speed Tracking

**Date:** 2026-05-09
**Previous Best:** 7% (Experiment 50 - Opponent Tail Following)

## Hypothesis

Track opponent's direction change rate (streak of same-direction moves):
- **Short streak (1-2)**: Opponent uncertain/trapped → be MORE aggressive (weight 8)
- **Medium streak (3-5)**: Normal play → normal aggression (weight 5)  
- **Long streak (6+)**: Opponent committed → be CONSERVATIVE (weight 3)

Also add head pressure when opponent is uncertain AND close.

## Implementation

### Opponent Direction Tracking
- Track previous opponent head position
- Count streak of consecutive same-direction moves
- Reset streak when opponent changes direction

### Adaptive Tail Following
- Adjust tail following weight based on streak
- Short streak = higher weight = more aggressive following
- Long streak = lower weight = more conservative

### Head Pressure Bonus
- When streak ≤ 2 (uncertain) AND opponent within 6 cells
- Add bonus: (6 - distance) * 15 for moving toward head

## Results

```
Run 1: red=6, tie=0, blue=94 (6%)
Run 2: red=6, tie=0, blue=94 (6%)
Run 3: red=6, tie=0, blue=94 (6%)
```

**Win Rate:** 6% (DROPPED from 7%)

## Analysis

Opponent speed tracking HURT performance.

### Why It Failed
1. **Direction streak doesn't correlate with vulnerability**: Bucatini changes direction frequently even when not trapped
2. **Aggression when "uncertain" backfires**: Bucatini isn't actually uncertain - they're just playing optimally
3. **Streak tracking is unreliable**: We can't reliably track opponent direction (only see them when close)
4. **Weight changes disrupt baseline**: The adaptive weights break Experiment 50's delicate balance

### What Went Wrong
- Assumed direction changes = uncertainty (false for bucatini)
- The tracking is incomplete (only see opponent when close)
- Aggressive play when opponent "changes direction" causes deaths

## Key Insight

**Bucatini's direction changes don't signal vulnerability.**

Bucatini changes direction frequently as part of optimal play, not because they're trapped or uncertain. Our heuristic assumption was wrong.

## Recommendation

**Abandon opponent speed tracking. Return to baseline.**

The simple tail following from Experiment 50 is superior to adaptive strategies based on opponent behavior.

---

*Experiment 76: FAILED - Win rate dropped to 6%*
