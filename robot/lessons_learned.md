# Snake AI: Lessons Learned & Path to Victory

> **Mission:** Beat bucatini_v3. No excuses. No failures.

---

## Executive Summary

**Current Performance:**
- Win Rate: **6%** (6 wins / 100 games)
- Survival: 200-300+ ticks
- Wall Collisions: ~0% (fixed with wall-first architecture)

**Status:** STUCK at 6% plateau. Need breakthrough innovations.

---

## Experiments Summary

| # | Experiment | Win Rate | Result |
|---|------------|----------|--------|
| 0 | Baseline (current) | 6% | Reference |
| 1 | Split when length >= 9 | 5% | ❌ Failed |
| 2 | Opponent head chasing | 6% | ❌ No change |
| 3 | Defensive head avoidance | 6% | ❌ No change |
| 4 | Opponent movement prediction | 6% | ❌ No change |
| 5 | Cut off opponent (food blocking) | 5% | ❌ Failed |
| 6 | Tail following | 5% | ❌ Failed |

---

## What Works ✅

### 1. Wall-First Priority Architecture
**Pattern:** Check wall danger BEFORE any pathfinding.

```rust
let dist_in_current_dir = distance_in_direction(x, y, current_dir);
if dist_in_current_dir <= 2 {
    // Emergency turn - skip all other processing
}
```

**Why it works:**
- Eliminates wall collisions (~0% now)
- Fast O(1) calculation
- Early exit saves CPU

### 2. Scoring-Based Move Selection
**Pattern:** Evaluate all valid moves, score them, pick best.

```rust
score = wall_distance * 50 + food_attraction * 60 + open_space * 100;
```

**Why it works:**
- Deterministic, no randomness
- Always has a valid move
- CPU cheap

### 3. Food Scanning (10-cell radius)
**Pattern:** Scan 10-radius around head every tick.

**Why it works:**
- Finds food reliably
- Bounded cost (~100 observe calls)
- Good balance of speed vs coverage

---

## What Doesn't Work ❌

### 1. Splitting
**Attempt:** Split when length >= 9 in safe positions.

**Result:** Win rate drops from 6% to 5%.

**Root Cause:**
- Both snakes become smaller and more vulnerable
- Opponent can target smaller snakes
- Risk outweighs benefit

### 2. Opponent Head Chasing
**Attempt:** Aggressively chase opponent head to force them into walls.

**Result:** Win rate unchanged at 6%.

**Root Cause:**
- Bucatini handles head-to-head well
- Chasing causes unsafe moves
- Wrong strategy for this opponent

### 3. Defensive Head Avoidance
**Attempt:** Heavy penalty when opponent head is within 5 cells.

**Result:** Win rate unchanged at 6%.

**Root Cause:**
- Too defensive - may starve
- Bucatini doesn't chase
- Doesn't address real problem

### 4. Opponent Movement Prediction
**Attempt:** Predict opponent direction and yield before collisions.

**Result:** Win rate unchanged at 6%.

**Root Cause:**
- Bucatini changes direction frequently
- Prediction too late to be useful
- Head-to-head isn't main problem

### 5. Cutting Off Opponent
**Attempt:** Move between opponent and food to block them.

**Result:** Win rate drops from 6% to 5%.

**Root Cause:**
- Blocking makes us vulnerable to walls
- Bucatini finds alternative paths
- We sacrifice food for ineffective blocking

### 6. Tail Following
**Attempt:** Follow our tail when food is far to create safe space.

**Result:** Win rate drops from 6% to 5%.

**Root Cause:**
- Too slow - Bucatini catches up
- Miss food opportunities
- Too passive for competitive mode

---

## Current Bottlenecks

### 1. Head-to-Head Collisions
**Problem:** When both snakes move toward each other, one dies. Bucatini likely wins most.

**Why we lose:**
- No opponent movement prediction
- No yielding when opponent has right of way
- Bucatini may have better head-to-head logic

### 2. Self-Collision (Long Snake)
**Problem:** Snake grows long and traps itself.

**Why we lose:**
- No long-term space awareness
- Chase food even into tight spaces
- No tail-following strategy

### 3. Opponent Advantage
**Problem:** Bucatini may be better optimized.

**Why we lose:**
- Unknown opponent strategy
- May have better food seeking
- May have better space management

---

## Breakthrough Ideas 🚀

### 1. Adaptive Strategy (HIGH PRIORITY)

**Concept:** When ahead (longer snake), play defensively. When behind, take risks.

**Approach:**
```rust
let our_length = get_length();
let opp_length = estimate_opponent_length(); // Track food eaten

if our_length > opp_length + 3 {
    // We're winning - prioritize survival
    wall_weight = 60;
    food_weight = 30;
} else {
    // We're losing - need to catch up
    wall_weight = 40;
    food_weight = 80;
}
```

**Why it might work:**
- Bucatini likely plays same strategy always
- We can adapt to game state
- Defensive play wins close games

**Experiment Needed:** Track food count, adjust weights dynamically.

---

### 2. Corridor Detection (HIGH PRIORITY)

**Concept:** Detect when entering narrow corridors and prioritize exit.

**Approach:**
```rust
// Check if we're in a corridor (only 2 open neighbors, aligned)
let neighbors = get_safe_neighbors();
if neighbors.len() == 2 {
    let dir1 = neighbors[0].direction();
    let dir2 = neighbors[1].direction();
    if are_opposite(dir1, dir2) {
        // We're in a corridor!
        // Score moves that go straight through
        if dir == current_direction {
            score += 100; // Strong bonus
        }
    }
}
```

**Why it might work:**
- Corridors are death traps if we turn
- Straight through is usually safest
- Prevents self-trapping

**Experiment Needed:** Detect 2-opposite-neighbor pattern, bonus for straight.

---

### 3. Aggressive Food Priority (MEDIUM PRIORITY)

**Concept:** When close to food, be MUCH more aggressive about getting it.

**Approach:**
```rust
if food_distance <= 5 {
    // VERY aggressive when food is close
    food_weight = 150;
    wall_weight = 30;  // Accept some risk for food
}
```

**Why it might work:**
- Grow faster than opponent
- Longer snake wins head-to-head
- Bucatini may be more conservative

**Experiment Needed:** Increase food weight when very close.

---

### 4. Opponent Length Tracking (MEDIUM PRIORITY)

**Concept:** Track opponent length to know if we're winning or losing.

**Approach:**
```rust
// Track food we've eaten
let our_food_count = ...;

// Estimate opponent length (they start at some base length)
let opp_food_count = ...; // Need to observe opponent body

let our_advantage = our_food_count - opp_food_count;
```

**Why it might work:**
- Know when to play aggressively vs defensively
- Adjust strategy based on game state

**Experiment Needed:** Track opponent body size over time.

---

## Strategic Recommendations

### Phase 1: Adaptive Strategy (Target: 10% win rate)
1. Track our food count
2. Estimate opponent length
3. Adjust weights based on game state
4. Play defensively when ahead

**Success Metric:** Win rate > 8%

### Phase 2: Corridor Detection (Target: 12% win rate)
1. Detect narrow corridors
2. Bonus for going straight
3. Test and tune

**Success Metric:** Self-collision deaths drop

### Phase 3: Aggressive Food Priority (Target: 15%+ win rate)
1. Very aggressive when food is close
2. Accept some risk for growth
3. Fine-tune all weights

**Success Metric:** Win rate > 12%

---

## Testing Protocol

For every change:
1. **Build:** `cargo build --release --target=wasm32-unknown-unknown`
2. **Benchmark:** `snake_runtime -r our.wasm -b bucatini_v3.wasm --json`
3. **Sample Size:** ≥100 games
4. **Record:**
   ```
   red: X
   tie: Y
   blue: Z
   win_rate: X/(X+Y+Z)
   ```
5. **Decision:**
   - If win_rate increases ≥2%: Keep
   - If win_rate decreases ≥2%: Revert
   - If change <2%: Test again with 200 games

---

## Critical Success Factors

1. **CPU Budget:** Every tick has ~60,000 cycles. Stay under 40,000.
2. **No Static Mut:** WASM doesn't support it.
3. **Bounded Search:** Max 50 cells for any flood-fill.
4. **Wall Priority:** Never override wall avoidance.
5. **Food Access:** Never sacrifice food access for "safety".

---

## Final Notes

**We must beat bucatini.** There is no scope for losing.

The current 6% win rate is not acceptable. We need breakthrough ideas, not incremental tweaks.

Focus on:
1. Adaptive strategy (exploit game state)
2. Corridor detection (prevent self-trapping)
3. Aggressive food priority (grow faster)

**Next experiment:** Implement adaptive strategy based on relative length. Test. Measure. Iterate.

---

*Document created: 2026-05-07*
*Last updated: 2026-05-08*
