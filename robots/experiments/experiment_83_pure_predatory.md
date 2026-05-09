# Experiment 83: Pure Predatory Behavior

**Date:** 2026-05-09
**Current Best:** 7% (Experiment 50 - Opponent Tail Following)
**Hypothesis:** Ignoring food entirely and focusing ONLY on killing the opponent will improve win rate.

## The Problem

After 82 experiments, we're stuck at 7%. All balanced approaches have failed.

## The Insight

What if we've been too PASSIVE? What if the answer is to go COMPLETELY AGGRESSIVE?

Instead of balancing food + survival + opponent tracking, what if we:
1. IGNORE food (let opponent eat, we don't care)
2. FOCUS ONLY on opponent head
3. Chase relentlessly until we force a kill

## The Hypothesis

By going FULL PREDATOR:
1. We force opponent to constantly evade
2. They make mistakes under pressure
3. We win through aggression, not survival
4. Food doesn't matter if we kill first

This is different from previous aggression experiments:
1. NOT "adaptive aggression" - ALWAYS aggressive
2. NOT "head-to-head" - PURE chase
3. NOT "balanced" - food is IRRELEVANT
4. ALL IN on killing

## Implementation Plan

### Step 1: Remove Food Attraction
- No food scanning
- No food bonus
- Food is irrelevant

### Step 2: Maximum Opponent Head Pressure
- Heavy bonus for moving toward opponent head
- Chase relentlessly
- No yielding

### Step 3: Minimal Survival
- Just avoid instant death (walls, body)
- No "open space" bonus
- No conservative play

### Step 4: Pure Chase Mode
- Score = wall_distance + opponent_head_attraction
- That's it

## Expected Outcome

**Best case:** Win rate increases to 10%+ (aggression works)
**Neutral:** Win rate stays at 7%
**Worst case:** Win rate drops to 0-2% (starvation/death)

## Risk Assessment

**EXTREME risk:** This is a radical departure from everything that's worked.

**Why this might work:**
1. Forces opponent mistakes
2. Completely different strategy class
3. Nothing left to lose
4. Bucatini might not handle pure aggression

**Why this might fail:**
1. We'll starve to death
2. Bucatini will out-survive us
3. Too extreme, no balance
4. All aggression experiments have failed

## If This Fails

After 83 experiments with only 1 success, we MUST:
1. Accept 7% as the hard ceiling
2. Try reverse-engineering bucatini
3. Seek external assistance
4. Try genetic/evolutionary approaches
5. Accept that bucatini_v3 is simply superior

---

*Plan created: 2026-05-09*
*Previous experiments: 82 (1 improvement, 81 failed/neutral)*
*Target: Break through the 7% ceiling with pure aggression*
*Last chance before accepting the ceiling*
