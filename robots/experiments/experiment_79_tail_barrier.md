# Experiment 79: Tail Barrier Strategy

**Date:** 2026-05-09
**Current Best:** 7% (Experiment 50 - Opponent Tail Following)
**Hypothesis:** Using our own tail position as a defensive barrier against the opponent will improve win rate.

## The Problem

After 78 experiments, we're stuck at 7%. The baseline tail following works but can't be improved through opponent-focused strategies.

## The Insight

We've been focusing on the OPPONENT's tail, but what about OUR OWN tail? 

Our tail:
1. Moves every tick (unless we eat)
2. Creates a "safe zone" behind us
3. Can be positioned to block opponent access to areas
4. Is essentially free territory control

## The Hypothesis

By strategically positioning our tail, we can:
1. Create defensive barriers that limit opponent movement
2. Force opponent into less optimal paths
3. Protect our access to food
4. Create "no-go zones" for the opponent

This is different from previous approaches:
1. Uses OUR body as a weapon (not just opponent's)
2. Creates passive territorial control
3. Works WITH tail following (complementary)
4. Doesn't require complex pathfinding

## Implementation Plan

### Step 1: Track Our Tail Position
- Already tracked in BodyCache
- Use tail position for scoring

### Step 2: Add "Tail Barrier" Bonus
- When opponent is close (≤10 cells)
- Bonus for moves that position our tail between us and opponent
- Creates a natural barrier

### Step 3: Add "Tail Protection" Bonus
- Bonus for moves that keep our tail in open space
- Prevents our tail from getting trapped
- Ensures we maintain our "barrier" capability

### Step 4: Combine with Tail Following
- Keep Experiment 50's opponent tail following
- Add our tail barrier bonus
- Both should work together

## Expected Outcome

**Best case:** Win rate increases to 8-10%
**Neutral:** Win rate stays at 7%
**Worst case:** Win rate drops to 5-6%

## Risk Assessment

**Medium risk:** This adds complexity but should complement existing logic.

**Why this might work:**
1. Adds a new dimension to scoring (our tail position)
2. Creates passive territorial control
3. Works with proven tail following
4. Simple calculation

**Why this might fail:**
1. Tail position is a byproduct, not directly controlled
2. Bonus might be too small to matter
3. Bucatini might not be affected by our tail position
4. Might disrupt baseline balance

## Alternative Ideas (If This Fails)

1. **Tick-based disruption**: Deterministic pattern changes at intervals
2. **Food baiting**: Leave food to lure opponent into danger
3. **Corner trapping**: Actively push opponent toward corners
4. **Speed matching**: Match opponent's apparent speed

---

*Plan created: 2026-05-09*
*Previous experiments: 78 (1 improvement, 77 failed/neutral)*
*Target: Break through the 7% ceiling using our own tail as a weapon*
