# Experiment 82: Poison Barrier Creation

**Date:** 2026-05-09
**Current Best:** 7% (Experiment 50 - Opponent Tail Following)
**Hypothesis:** Using leap to create poison barriers that block opponent movement will improve win rate.

## The Problem

After 81 experiments, we're stuck at 7%. All conventional approaches have failed.

## The Insight

Previous leap experiments (11, 25, 33, 49, 54, 64, 71, 72) all failed because:
- Leap was used for speed/escape
- Leap consumed length (shrank us)
- Poison placement was random/unintentional

What if we use leap for TERRITORIAL CONTROL instead?

## The Hypothesis

By leaping in SPECIFIC positions:
1. Leave poison that blocks opponent paths
2. Create "poison walls" that funnel opponent
3. Force opponent into dangerous positions
4. Win through positional advantage

Key difference: Leap when SAFE, not when TRAPPED.

## Implementation Plan

### Step 1: Identify Good Leap Positions
- Open space (we're safe after leap)
- Opponent is close (poison will affect them)
- Poison will block opponent path to food or escape

### Step 2: Leap Conditions
- Only leap if we have length >= 10 (can afford to shrink)
- Only leap if opponent is within 8 cells
- Only leap if current position is safe (open neighbors >= 3)
- Only leap if we haven't leaped recently (respect cooldown)

### Step 3: Poison Bonus
- After leaping, bonus for moves that keep opponent near poison
- Bonus for moves that use poison as a "wall"

## Expected Outcome

**Best case:** Win rate increases to 8-10%
**Neutral:** Win rate stays at 7%
**Worst case:** Win rate drops to 5-6%

## Risk Assessment

**High risk:** Leap shrinks us and all previous leap experiments failed.

**Why this might work:**
1. Different use case than previous leap experiments
2. Territorial control vs speed/escape
3. Poison as a weapon, not a byproduct
4. Only leaps when safe

**Why this might fail:**
1. Leap always shrinks us (disadvantage)
2. Bucatini might avoid poison easily
3. Leap opportunities rare
4. All previous leap experiments failed

## If This Fails

After 82 experiments with only 1 success, we may need to:
1. Accept 7% as the hard ceiling
2. Try reverse-engineering bucatini binary
3. Seek external assistance or collaboration
4. Try genetic/evolutionary approaches

---

*Plan created: 2026-05-09*
*Previous experiments: 81 (1 improvement, 80 failed/neutral)*
*Target: Break through the 7% ceiling with poison barriers*
