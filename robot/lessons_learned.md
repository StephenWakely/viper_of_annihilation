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

### 1. Opponent Movement Prediction (HIGH PRIORITY)

**Concept:** Predict where opponent head will be 1-2 ticks ahead.

**Approach:**
```rust
// Track opponent head position over last 3 ticks
let last_op_head = [prev1, prev2, prev3];

// Extrapolate direction
let opp_dir = predict_direction(last_op_head);

// Predict next 2 positions
let opp_next1 = apply_direction(opp_head, opp_dir);
let opp_next2 = apply_direction(opp_next1, opp_dir);

// Yield if collision predicted
if would_collide_with(our_next, opp_next1) {
    score -= 500; // Heavy penalty, yield
}
```

**Why it might work:**
- Bucatini moves deterministically
- We can yield before collision
- Simple direction prediction is cheap

**Experiment Needed:** Track opponent head, extrapolate, add yield logic.

---

### 2. Tail Following / Space Creation (HIGH PRIORITY)

**Concept:** When no food nearby, follow our own tail to create space.

**Approach:**
```rust
// Find tail position (last body segment)
let tail_pos = get_tail_position();

// When food is far (>15 cells away)
if food_distance > 15 {
    // Score moves that move toward tail
    let tail_dist = manhattan(our_pos, tail_pos);
    let next_tail_dist = manhattan(next_pos, tail_pos);
    score += (tail_dist - next_tail_dist) * 30;
}
```

**Why it might work:**
- Tail moves forward every tick, creating new space
- Following tail = guaranteed safe path
- Prevents self-trapping

**Experiment Needed:** Track tail position, add attraction when food is far.

---

### 3. Victory Condition Awareness (MEDIUM PRIORITY)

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

### 4. Corridor Detection (MEDIUM PRIORITY)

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

### 5. Opponent Length Tracking (LOW PRIORITY)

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

### Phase 1: Opponent Prediction (Target: 10% win rate)
1. Track opponent head for 3 ticks
2. Extrapolate direction
3. Add yield logic for predicted collisions

**Success Metric:** Head-to-head deaths drop significantly

### Phase 2: Tail Following (Target: 15% win rate)
1. Track tail position
2. Add tail attraction when food is far
3. Test and tune

**Success Metric:** Self-collision deaths drop

### Phase 3: Adaptive Strategy (Target: 25%+ win rate)
1. Track opponent length
2. Adjust weights based on game state
3. Fine-tune all weights

**Success Metric:** Win rate > 20%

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
1. Opponent prediction (they're predictable)
2. Tail following (creates guaranteed safe space)
3. Adaptive strategy (exploit game state)

**Next experiment:** Implement opponent head prediction. Test. Measure. Iterate.

---

*Document created: 2026-05-07*
*Last updated: 2026-05-08*
