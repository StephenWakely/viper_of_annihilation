# Experiment 78: Opponent Body Density & Coiling Detection

**Date:** 2026-05-09
**Current Best:** 7% (Experiment 50 - Opponent Tail Following)
**Hypothesis:** Detecting if opponent is "coiled" (vulnerable) vs "stretched" (safe) will allow us to adjust aggression appropriately.

## The Problem

After 77 experiments, we're stuck at 7%. The baseline tail following works but can't be improved through parameter tuning or tracking improvements.

## The Insight

Bucatini might be vulnerable when:
- Their body is "coiled" - segments clustered in a small area
- They're trapped against walls with limited escape routes
- Their own body blocks their movement options

We can detect this by measuring **body density** - the ratio of visible body segments to the area they occupy.

## The Hypothesis

**High density (coiled)** = Opponent is vulnerable → Be MORE aggressive
**Low density (stretched)** = Opponent is safe → Be MORE conservative

This is different from previous approaches:
1. Measures OPPONENT geometry, not our state
2. Simple calculation - count segments in radius
3. Doesn't require pathfinding or complex prediction
4. Works WITH tail following, not as replacement

## Implementation Plan

### Step 1: Calculate Opponent Body Density
- Track all visible opponent body segments (already done in food scan)
- Calculate bounding box of visible segments
- Density = segment_count / (width * height of bounding box)
- If density > threshold (e.g., 0.5), opponent is "coiled"

### Step 2: Adjust Strategy Based on Density
**When opponent is COILED (high density):**
- Increase tail following weight (5 → 8)
- Add bonus for moves that further restrict opponent space
- Be more willing to go for head-to-head if close

**When opponent is STRETCHED (low density):**
- Decrease tail following weight (5 → 3)
- Increase focus on our own space and safety
- Play more conservatively

### Step 3: Add Space Restriction Bonus
- When opponent is coiled, bonus for moves that reduce their accessible space
- Calculate: number of opponent-visible-cells that would be blocked by our move
- Small bonus (10-20 points) to avoid disrupting baseline

## Expected Outcome

**Best case:** Win rate increases to 8-10%
**Neutral:** Win rate stays at 7%
**Worst case:** Win rate drops to 5-6%

## Risk Assessment

**Medium risk:** This adds complexity to the scoring system.

**Why this might work:**
1. Exploits actual opponent vulnerability (coiling)
2. Adapts to opponent geometry, not just position
3. Conservative baseline when opponent is strong
4. Aggressive when opponent is weak

**Why this might fail:**
1. Bucatini might not coil up often enough
2. Density calculation might be noisy (partial visibility)
3. Weight adjustments might disrupt baseline balance
4. Opponent might have counter-strategy

## Fallback Plan

If density detection is too noisy:
- Fall back to simple "count visible segments" heuristic
- More segments = more coiled = more aggressive
- Simpler, more robust calculation

## Alternative Ideas (If This Fails)

1. **Baiting strategy**: Leave food to lure opponent into danger
2. **Our tail as weapon**: Position our tail to block opponent
3. **Edge exploitation**: Bucatini prefers center; we use edges
4. **Tick-based disruption**: Vary moves at specific intervals

---

*Plan created: 2026-05-09*
*Previous experiments: 77 (1 improvement, 76 failed/neutral)*
*Target: Break through the 7% ceiling*
