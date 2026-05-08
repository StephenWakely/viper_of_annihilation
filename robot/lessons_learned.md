# Snake AI: Lessons Learned & Path to Victory

> **Mission:** Beat bucatini_v3. No excuses. No failures.

---

## Executive Summary

After extensive experimentation, we've transformed the snake from a naive random-walker (0% win rate, dies in 1-21 ticks) to a scoring-based survivor (2% win rate, survives 200+ ticks). However, we're stuck at 2% and need breakthrough innovations to win.

**Current Performance:**
- Win Rate: 2% (2 wins / 100 games)
- Survival: 200-300+ ticks (vs 1-21 originally)
- Main Death Causes: Head-to-head (33%), Self-collision (31%), Poison (24%)

---

## What Works ✅

### 1. Scoring-Based Move Selection
**Pattern:** Evaluate all 3-4 valid moves, score them, pick best.

```rust
for dir in [North, South, East, West] {
    if dir == opposite { continue; }
    if !is_safe(nx, ny) { continue; }
    score = wall_distance * 20 + food_attraction * 60 + open_space * 10;
    if score > best { best = score; best_dir = dir; }
}
```

**Why it works:**
- Deterministic, no randomness
- Always has a valid move
- CPU cheap (~1000 cycles)

### 2. Wall Avoidance (Critical)
**Pattern:** Score = min_distance_to_wall * 20

**Why it works:**
- Prevents arena boundary deaths (0% now vs 100% before)
- Keeps snake in center where there's more space
- Simple, O(1) calculation

### 3. Food Seeking
**Pattern:** Scan 12-radius around head, prefer moves that reduce distance

**Why it works:**
- Only 2% die from hunger (vs 100% before)
- Enables long-term survival
- Scan is bounded and fast

### 4. Look-Ahead (1-2 steps)
**Pattern:** Check if next-next cell is also safe

**Why it works:**
- Avoids immediate traps
- Prevents cornering
- Cheap to compute

### 5. Open Space Bonus
**Pattern:** Count safe neighbors, bonus if ≥3, penalty if ≤1

**Why it works:**
- Avoids dead ends
- Encourages moves with escape routes
- Simple neighbor count

---

## What Doesn't Work ❌

### 1. Full Flood-Fill for Space Checking
**Attempt:** BFS from each candidate move to count reachable cells.

**Result:** Catastrophic. Arena collisions spike to 49-98%, win rate drops to 0%.

**Root Cause:**
- CPU budget exceeded (~60,000 cycles/tick)
- Large visited arrays cause WASM validation failures
- Time spent on flood-fill = time not spent making good decisions

**STRICT RULE:** Never run unbounded BFS/flood-fill in the hot tick loop. If you must, cap at 50 cells max and use tiny fixed-size arrays.

### 2. Aggressive Head Avoidance
**Attempt:** Avoid any move where opponent head is nearby.

**Result:** 94% die from hunger. Snake becomes too cowardly to reach food.

**Root Cause:**
- Food is often behind opponent
- Avoiding all head proximity = avoiding all food
- Snake starves instead of competing

**STRICT RULE:** Only avoid opponent head if directly in path. Don't avoid "nearby" heads.

### 3. Length-Based Conservatism
**Attempt:** Penalize risky moves more when snake is long.

**Result:** Increases wall collisions (37% vs 0%). Snake gets too scared to move.

**Root Cause:**
- Wall avoidance and risk avoidance conflict
- Snake huddles in corners trying to be "safe"
- Becomes predictable and easy to trap

**STRICT RULE:** Wall distance must always have highest priority. Nothing overrides survival.

### 4. Static Memory/Caching (static mut)
**Attempt:** Cache arena state between ticks to avoid observe() calls.

**Result:** WASM validation failures. Snake crashes.

**Root Cause:**
- WASM doesn't support static mut in this runtime
- Memory safety violations

**STRICT RULE:** No static mut. No arena caching. Accept observe() cost.

### 5. Complex Food Scanning
**Attempt:** Spiral patterns, corner checking, multi-pass scans.

**Result:** CPU timeout, arena collisions, or no improvement.

**Root Cause:**
- More scan radius = more observe() calls = CPU budget exceeded
- Complexity doesn't improve food finding significantly

**STRICT RULE:** Food scan radius ≤ 12. Simple square scan. One pass.

---

## Current Bottlenecks (Why We're at 2%)

### 1. Head-to-Head Collisions (33% of deaths)
**Problem:** When both snakes move toward each other, one dies. Bucatini wins most.

**Why we lose:**
- Bucatini likely has better head-to-head prediction
- We don't predict opponent's next move
- We don't yield when opponent has right of way

### 2. Self-Collision (31% of deaths)
**Problem:** Snake grows long and traps itself.

**Why we lose:**
- No long-term space awareness
- We chase food even when it leads to tight spaces
- No "tail following" strategy to create space

### 3. Poison (24% of deaths)
**Problem:** We hit poison trails left by leaps/splits.

**Why we lose:**
- SDK doesn't expose poison in ObservationItem
- We can't detect or avoid poison
- Permanent damage accumulates

---

## Breakthrough Ideas to Explore 🚀

### 1. **Opponent Head Prediction** (High Priority)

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

// Avoid moves that would collide with predicted positions
if would_collide_with(our_next, opp_next1) {
    score -= 200; // Heavy penalty
}
```

**Why it might work:**
- Bucatini moves deterministically most of the time
- We can yield before collision happens
- Simple direction prediction is cheap

**Experiment:** Track opponent head for 3 ticks, extrapolate, add collision penalty.

---

### 2. **Tail Following / Space Creation** (High Priority)

**Concept:** When no food nearby, follow our own tail to create space.

**Approach:**
```rust
// Find tail position (last body segment)
let tail_pos = get_tail_position(); // Need to track this

// When food is far (>15 cells away)
if food_distance > 15 {
    // Score moves that move toward tail
    let tail_dist = manhattan(our_pos, tail_pos);
    let next_tail_dist = manhattan(next_pos, tail_pos);
    score += (tail_dist - next_tail_dist) * 30; // Prefer moving toward tail
}
```

**Why it might work:**
- Tail moves forward every tick, creating new space
- Following tail = guaranteed safe path (tail was safe last tick)
- Prevents self-trapping

**Experiment:** Track tail position, add attraction when food is far.

---

### 3. **Victory Condition Awareness** (Medium Priority)

**Concept:** When ahead (longer snake, more food), play defensively. When behind, take risks.

**Approach:**
```rust
let our_length = get_length();
let opp_length = estimate_opponent_length(); // Track food eaten

if our_length > opp_length + 3 {
    // We're winning - prioritize survival
    wall_weight = 40;
    food_weight = 30;
    risk_penalty = 100;
} else {
    // We're losing - need to catch up
    wall_weight = 20;
    food_weight = 80;
    risk_penalty = 20;
}
```

**Why it might work:**
- Bucatini likely plays same strategy always
- We can adapt to game state
- Defensive play wins close games

**Experiment:** Track our food count, adjust weights dynamically.

---

### 4. **Corridor Detection** (Medium Priority)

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
- Prevents self-trapping in narrow spaces

**Experiment:** Detect 2-opposite-neighbor pattern, bonus for straight.

---

### 5. **Leap/Split Detection** (Low Priority)

**Concept:** Detect when opponent leaps or splits, avoid the area.

**Approach:**
```rust
// Detect leap: opponent suddenly disappears from adjacent cell
if opponent_was_nearby && !opponent_is_nearby {
    // They probably leaped
    // Avoid area where they might have left poison
    score -= 50 for cells in leap_radius;
}

// Detect split: opponent length suddenly decreases by ~4
if prev_opp_length > opp_length + 3 {
    // They split! New snake nearby.
    // Avoid area aggressively
    score -= 100 for cells near split_location;
}
```

**Why it might work:**
- Leaps leave poison (permanent damage)
- Splits create new threats
- Early detection = avoid damage

**Experiment:** Track opponent length/position, detect anomalies.

---

### 6. **Randomized Tie-Breaking** (Low Priority)

**Concept:** When two moves have equal score, pick randomly.

**Approach:**
```rust
if score == best_score {
    if rand(0, 2) == 1 {
        best_direction = dir; // Randomly switch
    }
}
```

**Why it might work:**
- Makes our behavior less predictable
- Bucatini might exploit deterministic patterns
- Small edge in close games

**Experiment:** Add 50% random tie-breaker.

---

### 7. **Hysteresis / Momentum** (Low Priority)

**Concept:** Don't change direction too frequently.

**Approach:**
```rust
// Track direction changes
if dir != current_direction {
    if direction_changes_last_5_ticks >= 3 {
        score -= 50; // Penalize frequent turning
    }
}
```

**Why it might work:**
- Smooth movement is more efficient
- Less likely to trap ourselves
- Bucatini might zigzag, we flow

**Experiment:** Penalize direction changes if too frequent.

---

## Strategic Recommendations

### Phase 1: Fix Head-to-Head (Target: 10% win rate)
1. Implement opponent head prediction (Idea #1)
2. Add collision penalty for predicted positions
3. Test against bucatini

**Success Metric:** Head-to-head deaths drop from 33% to <15%

### Phase 2: Fix Self-Collision (Target: 20% win rate)
1. Implement tail following (Idea #2)
2. Add corridor detection (Idea #4)
3. Test and tune

**Success Metric:** Self-collision deaths drop from 31% to <15%

### Phase 3: Adaptive Strategy (Target: 40%+ win rate)
1. Implement victory condition awareness (Idea #3)
2. Add randomized tie-breaking (Idea #6)
3. Fine-tune all weights

**Success Metric:** Win rate > 40%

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

The current 2% win rate is not acceptable. We need breakthrough ideas, not incremental tweaks.

Focus on:
1. Opponent prediction (they're predictable)
2. Tail following (creates guaranteed safe space)
3. Adaptive strategy (exploit game state)

**Next experiment:** Implement opponent head prediction. Test. Measure. Iterate.

---

*Document created: 2026-05-07*
*Last updated: 2026-05-07*
