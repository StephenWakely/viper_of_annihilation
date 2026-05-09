# Experiment 80: Food Baiting Strategy

**Date:** 2026-05-09
**Current Best:** 7% (Experiment 50 - Opponent Tail Following)
**Hypothesis:** Deliberately leaving food in dangerous positions to lure opponent into traps will improve win rate.

## The Problem

After 79 experiments, we're stuck at 7%. All direct approaches have failed. We need something truly creative.

## The Insight

What if the optimal move is sometimes to NOT go for food?

Food can be used as a TRAP:
1. Food near walls = dangerous for whoever eats it
2. Food in tight spaces = limits movement after eating
3. Food near opponent's body = they might get trapped eating it

## The Hypothesis

By identifying "dangerous food" and deliberately avoiding it, we can:
1. Lure opponent into dangerous positions
2. Force them to take risky moves to get food
3. Create situations where they trap themselves
4. Win through opponent error rather than our aggression

This is different from previous approaches:
1. We're not trying to be better at getting food
2. We're using food as a WEAPON
3. Deliberate "suboptimal" play for strategic gain
4. Exploits opponent's need to grow

## Implementation Plan

### Step 1: Identify "Dangerous Food"
- Food within 3 cells of wall
- Food in narrow corridors (≤2 open neighbors)
- Food near opponent's body (they might get trapped)

### Step 2: Add "Bait Penalty"
- When food is dangerous, add penalty to its attraction
- This makes us avoid it
- Opponent might still go for it

### Step 3: Add "Trap Bonus"
- If opponent is close to dangerous food
- Bonus for positioning ourselves to benefit if they take the bait
- We wait nearby, ready to capitalize

### Step 4: Conservative Fallback
- Only activate baiting when we're ahead or equal in length
- Don't bait when we're behind (need the food)
- Safety first - don't starve ourselves

## Expected Outcome

**Best case:** Win rate increases to 8-10%
**Neutral:** Win rate stays at 7%
**Worst case:** Win rate drops to 5-6%

## Risk Assessment

**High risk:** This goes against the fundamental goal of getting food.

**Why this might work:**
1. Exploits opponent's need to grow
2. Creates traps without direct aggression
3. Passive strategy - opponent makes the mistake
4. Works when we're ahead in length

**Why this might fail:**
1. Bucatini might recognize traps
2. We might starve ourselves
3. Food positions might not be trap-worthy often enough
4. Opponent might not take the bait

## Alternative Ideas (If This Fails)

1. **Speak function abuse**: Try to disrupt opponent with messages
2. **Leap as emergency exit only**: Never leap unless truly trapped
3. **Tick-based pattern**: Deterministic variation at specific intervals
4. **Accept 7%**: This might be the hard ceiling

---

*Plan created: 2026-05-09*
*Previous experiments: 79 (1 improvement, 78 failed/neutral)*
*Target: Break through the 7% ceiling using food as a weapon*
