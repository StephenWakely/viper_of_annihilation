# Experiment 71: Tail Following Variants & Parameter Tuning

**Date:** 2026-05-09
**Hypothesis:** Fine-tuning tail following parameters and adding complementary bonuses will break through the 7% ceiling.

## Background

After 70 experiments, the best win rate achieved is 7% (Experiment 50: Opponent Tail Following). All subsequent experiments (52-70) have failed to improve beyond this ceiling.

Experiment 50's implementation:
- Track opponent body segments during food scan
- Use furthest segment as tail estimate  
- Add attraction bonus: `(15 - distance) * 5` for distances < 15
- Only activates when opponent is visible

## Variants Tested

### 71a: Body Density Awareness
**Hypothesis:** Analyzing opponent body distribution and moving away from dense clusters would constrain opponent more.

**Result:** 0% - CATASTROPHIC FAILURE

**Root Cause:**
- Extra scanning for body segments was too expensive (CPU budget)
- Complex logic introduced bugs
- Disrupted the delicate balance of the baseline

### 71b: Proximity-Based Food Priority
**Hypothesis:** When opponent is close, prioritize food more aggressively to win the growth race.

**Result:** 6% - FAILED

**Root Cause:**
- Increased food priority caused risky moves
- Opponent proximity detection interfered with tail following
- Aggressive food seeking led to more deaths

### 71c: Directional Efficiency Bonus
**Hypothesis:** Adding bonus for moves that directly approach the tail would make following more efficient.

**Result:** 6% - FAILED

**Root Cause:**
- Directional bonus conflicted with tail distance bonus
- Caused suboptimal path choices
- Added complexity without benefit

### 71d: Aggressive Tail Following
**Hypothesis:** When opponent is very close, compete aggressively for food instead of following tail.

**Result:** 6% - FAILED

**Root Cause:**
- Mode switching caused inconsistent behavior
- Aggressive mode led to more collisions
- Tail following works best when consistent

### 71e: Space Optimization Bonus
**Hypothesis:** Small bonus for moves that increase accessible space would complement tail following.

**Result:** 2% - CATASTROPHIC FAILURE

**Root Cause:**
- Space calculation was expensive
- Bonus interfered with tail following priority
- Caused snake to prioritize space over engagement

### 71f: Optimal Distance Tail Following
**Hypothesis:** Maintaining optimal distance (5-10 cells) from tail would be better than just following.

**Result:** 5% - FAILED

**Root Cause:**
- Distance penalties conflicted with attraction bonus
- Too complex for the simple baseline
- Disrupted the working logic

### 71g: Strategic Leap Usage
**Hypothesis:** Using leap strategically when opponent is close would create poison barriers and speed advantage.

**Result:** 7% - NO IMPROVEMENT

**Root Cause:**
- Leap opportunities were rare
- Poison barriers didn't constrain bucatini enough
- Length loss from leap hurt long-term

### 71h: Aggressive Leap Strategy
**Hypothesis:** More frequent leaping when moving toward opponent would create more poison trails.

**Result:** 7% - NO IMPROVEMENT

**Root Cause:**
- Same as 71g - poison not constraining enough
- Frequent leaping reduced our length
- bucatini navigates around poison easily

### 71i: Improved Tail Tracking
**Hypothesis:** Better tracking of opponent's actual tail (furthest segment from head) would improve following.

**Result:** 2% - CATASTROPHIC FAILURE

**Root Cause:**
- Extra scanning during food observation was too expensive
- More accurate tail estimate caused weird behavior
- CPU budget issues

### 71j: Tail Following Weight Tuning (weight=6)
**Hypothesis:** Increasing tail following weight from 5 to 6 would strengthen the strategy.

**Result:** 7% - NO IMPROVEMENT

**Root Cause:**
- Parameter already near-optimal
- Small changes don't break through ceiling

### 71k: Tail Following Distance Tuning (threshold=18)
**Hypothesis:** Increasing distance threshold from 15 to 18 would engage opponent earlier.

**Result:** 7% - NO IMPROVEMENT

**Root Cause:**
- Parameter already near-optimal
- Larger engagement range didn't help

## Summary of Results

| Variant | Win Rate | Result |
|---------|----------|--------|
| Baseline (Ex 50) | 7% | Reference |
| 71a: Body Density | 0% | ❌ Catastrophic |
| 71b: Food Priority | 6% | ❌ Failed |
| 71c: Directional | 6% | ❌ Failed |
| 71d: Aggressive | 6% | ❌ Failed |
| 71e: Space Opt | 2% | ❌ Catastrophic |
| 71f: Optimal Dist | 5% | ❌ Failed |
| 71g: Strategic Leap | 7% | ❌ No Improvement |
| 71h: Aggressive Leap | 7% | ❌ No Improvement |
| 71i: Better Tracking | 2% | ❌ Catastrophic |
| 71j: Weight=6 | 7% | ❌ No Improvement |
| 71k: Dist=18 | 7% | ❌ No Improvement |

## Key Findings

1. **The 7% ceiling is EXTREMELY HARD** - After 11 variants, none broke through
2. **Parameter tuning has diminishing returns** - Small changes don't help
3. **Complexity breaks the baseline** - Any substantial modification either fails or is neutral
4. **Leap strategies don't work** - Poison barriers don't constrain bucatini enough
5. **The baseline is near-optimal** - Experiment 50's simple approach is the best achievable

## Conclusion

**FAILED** - No improvement over the 7% baseline. The tail following approach has been exhaustively tuned and variant-tested. The 7% ceiling remains unbroken.

After 71 experiments total:
- 1 improvement (Ex 50: 6% → 7%)
- 70 failures/neutrals

**The 7% win rate appears to be the HARD LIMIT for implementable strategies within WASM constraints.**

## Recommendations

To beat bucatini_v3, we likely need:
1. Techniques beyond current WASM constraints
2. Insights we don't have access to
3. A fundamentally different approach not yet conceived
4. External assistance or reverse engineering of bucatini

---

*Experiment completed: 2026-05-09*
*Result: FAILED - 7% ceiling remains*
*Total experiments: 71, Total improvements: 1*
