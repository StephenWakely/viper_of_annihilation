# Experiment 81: Ultra-Simple Survival + Tail Following ONLY

**Date:** 2026-05-09
**Current Best:** 7% (Experiment 50 - Opponent Tail Following)
**Hypothesis:** Stripping away all complexity and focusing ONLY on survival + tail following will improve win rate.

## The Problem

After 80 experiments, we're stuck at 7%. Every modification to the baseline either fails or is neutral. The baseline has grown complex with many scoring factors.

## The Insight

What if the answer is SIMPLICITY?

The baseline has many scoring factors:
- Wall distance
- Food attraction
- Open neighbors
- Lookahead
- Straight preference
- Opponent tail following

What if we strip it down to ESSENTIALS ONLY?

## The Hypothesis

By focusing ONLY on:
1. Wall avoidance (survival)
2. Body avoidance (survival)
3. Opponent tail following (proven winner)

We might achieve better results by:
1. Removing noise from scoring
2. Making decisions more deterministic
3. Focusing on what actually works

## Implementation Plan

### Step 1: Minimal Scoring
- Wall distance (essential for survival)
- Opponent tail following (proven to work)
- NOTHING ELSE

### Step 2: Remove Extra Bonuses
- No food attraction
- No open neighbors bonus
- No lookahead
- No straight preference

### Step 3: Pure Survival Mode
- Just avoid death
- Follow opponent tail
- Let the game play out

## Expected Outcome

**Best case:** Win rate increases to 8-10%
**Neutral:** Win rate stays at 7%
**Worst case:** Win rate drops to 3-5%

## Risk Assessment

**High risk:** This is a radical simplification that might cause starvation.

**Why this might work:**
1. Removes noise from decision making
2. Focuses on what actually works (tail following)
3. More deterministic behavior
4. Less CPU usage

**Why this might fail:**
1. We might starve without food attraction
2. Food positioning matters
3. Bucatini might exploit our passivity
4. Too simple to compete

## Alternative Ideas (If This Fails)

1. **Accept 7% ceiling**: This might be the best achievable
2. **Reverse-engineer bucatini**: Study the binary
3. **Try completely new approaches**: Genetic algorithms, etc.
4. **External assistance**: Get help from outside

---

*Plan created: 2026-05-09*
*Previous experiments: 80 (1 improvement, 79 failed/neutral)*
*Target: Break through the 7% ceiling with radical simplicity*
