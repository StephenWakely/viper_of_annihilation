# Experiment 76 Plan: Opponent Speed Tracking

**Date:** 2026-05-09
**Current Best:** 7% (Experiment 50 - Opponent Tail Following)

## The Problem

After 75 experiments, we're stuck at a 7% win rate. The only improvement we've found is Experiment 50's simple tail following. Every modification to it has failed or been neutral.

## The Hypothesis

Bucatini might be changing direction at a specific rate. If we can track this:
- **High direction change rate** = opponent is uncertain/trapped → be MORE aggressive
- **Low direction change rate** = opponent is confident/clear path → be more CONSERVATIVE

This is different from previous adaptive strategies because:
1. We're tracking OPPONENT behavior, not our own state
2. The adaptation is based on observable metrics (direction changes)
3. It's reactive, not proactive

## Implementation Plan

### Step 1: Track Opponent Direction Changes
- Store previous opponent head position
- Each tick, check if opponent moved in same direction as last tick
- Count "streak" of same-direction moves

### Step 2: Adjust Tail Following Based on Streak
- **Short streak (1-2)**: Opponent changing often → increase tail following aggression (weight 8)
- **Medium streak (3-5)**: Normal play → normal aggression (weight 5)
- **Long streak (6+)**: Opponent committed → decrease aggression (weight 3)

### Step 3: Add Head Pressure When Opponent is Uncertain
- When opponent streak is short AND close (≤8 cells)
- Add small bonus for moving toward opponent head
- This pressures an uncertain opponent

## Expected Outcome

**Best case:** Win rate increases to 8-10%
**Neutral:** Win rate stays at 7%
**Worst case:** Win rate drops to 5-6%

## Risk Assessment

**Low risk:** The baseline tail following is still active, just with modified weights.

**Why this might work:**
1. Exploits opponent uncertainty
2. Adapts to opponent behavior, not our state
3. Conservative when opponent is strong, aggressive when weak

**Why this might fail:**
1. Bucatini might have consistent direction patterns
2. Direction changes might not correlate with vulnerability
3. Weight adjustments might disrupt baseline balance

## Alternative Ideas (If This Fails)

1. **Flood-fill dead-end detection**: Very limited BFS to check if move leads to trap
2. **Opponent body density tracking**: Track how "coiled" opponent is
3. **Food competition awareness**: When both close to same food, go ALL IN
4. **Leap as last resort**: Only leap when trapped (not tried this way before)

---

*Plan created: 2026-05-09*
*Previous experiments: 75 (1 improvement, 74 failed/neutral)*
