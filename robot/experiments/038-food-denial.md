# Experiment 38: Food Denial Strategy

**Date:** 2026-05-09
**Status:** Pending
**Previous Win Rate:** 6%
**Target Win Rate:** ≥10%

---

## Hypothesis

After 37 failed experiments focusing on OUR survival and growth, we propose a fundamentally different strategy: **DENY FOOD TO OPPONENT**.

**Core Insight:** Instead of optimizing for our own growth, optimize for preventing opponent from growing. If they can't eat, they can't grow, and eventually they'll die.

---

## Why This Is Different

| Previous Approach | This Approach |
|-------------------|---------------|
| "How do I get food?" | "How do I BLOCK opponent from food?" |
| Self-focused | Opponent-focused |
| Grow fast to win | Starve opponent to win |
| Experiment 5: Cut off opponent (failed) | Different implementation - systematic denial |

**Key Difference:** Exp 5 tried to cut off opponent randomly. This experiment SYSTEMATICALLY intercepts food based on relative positions.

---

## Implementation

### Food Interception Logic

1. Find nearest food
2. Calculate distance from US to food
3. Calculate distance from OPPONENT to food
4. If opponent is closer OR equal distance:
   - Move toward food to intercept
   - Priority: get there first or block their path
5. If we're closer:
   - Take the food (we earned it)

### Scoring Adjustment

```rust
// If opponent is closer to food, prioritize interception
if let Some(food) = food_pos {
    let our_dist = manhattan_distance(head_x, head_y, food_x, food_y);
    let opp_dist = manhattan_distance(opp_head_x, opp_head_y, food_x, food_y);
    
    if opp_dist <= our_dist {
        // Opponent might get this food - try to intercept!
        score += (our_dist - opp_dist) * 100;  // Bonus for getting there first
    }
}
```

---

## Expected Outcomes

### Best Case (Win Rate ≥10%)
- Bucatini relies on food for growth
- Food denial slows them down
- We out-survive them

### Neutral Case (Win Rate 5-7%)
- Bucatini finds alternative food
- Food denial doesn't significantly impact them
- No meaningful improvement

### Worst Case (Win Rate <3%)
- We starve ourselves trying to block
- Bucatini easily bypasses our blocks
- We die from starvation

---

## Risk Assessment

**Risk Level:** MEDIUM

**Why it might work:**
- Bucatini needs food to grow
- Systematic interception is different from random blocking
- Exp 5 failed because it wasn't focused on food specifically
- Growth disadvantage compounds over time

**Why it might fail:**
- We also need food to survive
- Blocking might put us in dangerous positions
- Bucatini might find food easily anyway
- Experiment 5 already showed blocking doesn't work well

---

## Testing Protocol

1. Build: `cargo build --release --target=wasm32-unknown-unknown`
2. Benchmark: `snake_runtime -r our.wasm -b bucatini_v3.wasm --json`
3. Sample: ≥100 games
4. Record: red/tie/blue/win_rate

---

## Rollback Plan

If win rate <4%:
1. Revert to baseline
2. Document failure
3. Consider if opponent-focused strategies are fundamentally wrong

---

*Created: 2026-05-09*
*Experiment #38 of unknown total*
