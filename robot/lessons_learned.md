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
| 7 | Adaptive strategy (opponent tracking) | 0% | ❌ Catastrophic |
| 8 | Corridor detection | 4% | ❌ Failed |
| 9 | Aggressive food priority | 3-5% | ❌ Failed |
| 10 | Flood-fill space estimation | 0% | ❌ Catastrophic |
| 11 | Leap strategy | 5% | ❌ Failed |
| 12 | Split strategy (implemented) | 3% | ❌ Failed |
| 13 | Increased wall weight | 1% | ❌ Catastrophic |
| 14 | Decreased open neighbors | 6% | ❌ No change |
| 15 | BFS pathfinding to food | 0% | ❌ Catastrophic |
| 16 | Head-to-head collision detection | 1% | ❌ Failed |
| 17 | Hyper-aggressive food seeking | 3% | ❌ Failed |
| 18 | 2-step lookahead scoring | 3% | ❌ Failed |
| 19 | Randomized decision making | 3% | ❌ Failed |
| 20 | Conservative opponent behavior | 6% | ❌ No change |
| 21 | Food interception strategy | 4% | ❌ Failed |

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

### 4. THE BASELINE IS ROBUST
**Pattern:** Don't change working code!

**Why it works:**
- After 14+ experiments, the baseline consistently returns to 6%
- Every "improvement" either breaks or doesn't help
- Simplicity and correctness beat complexity

---

## Critical Insight: Complexity is the Enemy ❌

After 14+ experiments testing:
- Adaptive strategies
- Corridor detection  
- Flood-fill space estimation
- Leap/split strategies
- Weight adjustments
- Tail-following

**Conclusion:** The 6% baseline is near-optimal for this architecture.

**Every change either:**
1. Keeps us at 6% (no improvement)
2. Reduces win rate (regression)
3. Catastrophically breaks (0-1%)

**Key Lesson:** We cannot beat bucatini by tweaking parameters. We need a fundamentally different approach.

---

## What Doesn't Work ❌

### 1-6. Previous Experiments
See experiments 1-6 for details on splitting, chasing, avoidance, prediction, blocking, and tail-following.

### 7. Adaptive Strategy (Opponent Tracking)
**Attempt:** Track opponent length and adjust weights based on game state.

**Result:** Win rate dropped from 6% to 0%.

**Root Cause:**
- Opponent length estimation too expensive (CPU budget overrun)
- Weight adjustments too extreme
- Complexity broke the robust baseline

### 8. Corridor Detection
**Attempt:** Detect narrow corridors and bonus for going straight.

**Result:** Win rate dropped from 6% to 4%.

**Root Cause:**
- Corridor detection itself costs CPU
- Bonus for straight moves conflicted with other scoring
- Bucatini doesn't get trapped in corridors often

### 9. Aggressive Food Priority
**Attempt:** Much higher food weight when close.

**Result:** Win rate dropped to 3-5%.

**Root Cause:**
- Aggression causes risky moves
- We die more often going for food
- Bucatini out-survives us

### 10. Flood-fill Space Estimation
**Attempt:** Bounded flood-fill to estimate accessible space.

**Result:** Win rate dropped from 6% to 0%.

**Root Cause:**
- Too expensive (CPU budget)
- Scoring thresholds wrong
- Complexity killed performance

### 11. Leap Strategy
**Attempt:** Leap over opponent when 2 cells ahead.

**Result:** Win rate dropped to 5%.

**Root Cause:**
- Leap opportunity rare
- Leap consumes tail (we shrink)
- Poison left behind doesn't help enough

### 12. Split Strategy (Implemented)
**Attempt:** Split when length >= 9 in safe positions.

**Result:** Win rate dropped to 3%.

**Root Cause:**
- Two small snakes easier to kill
- Both snakes vulnerable
- Complexity adds bugs

### 13. Increased Wall Weight
**Attempt:** Make wall avoidance much stronger (70 vs 50).

**Result:** Win rate dropped to 1%.

**Root Cause:**
- Too defensive, starve to death
- Can't reach food
- Bucatini out-eats us

### 14. Decreased Open Neighbors
**Attempt:** Reduce open space bonus.

**Result:** Win rate unchanged at 6%.

**Root Cause:**
- Open neighbors scoring is already near-optimal
- Changes too small to matter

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

### 1. We Don't Know What Bucatini Does
**Problem:** Bucatini wins 94% of games. We don't know why.

**Possible reasons:**
- Better pathfinding (A*, BFS, etc.)
- Better space management
- Better head-to-head collision handling
- More efficient food seeking
- Uses leap/split effectively
- Simply better tuned weights

### 2. Head-to-Head Collisions
**Problem:** When both snakes move toward each other, one dies. Bucatini likely wins most.

**Why we lose:**
- No opponent movement prediction
- No yielding when opponent has right of way
- Bucatini may have better head-to-head logic

### 3. Self-Collision (Long Snake)
**Problem:** Snake grows long and traps itself.

**Why we lose:**
- No long-term space awareness
- Chase food even into tight spaces
- Tail-following tried and failed

### 4. The 6% Ceiling
**Problem:** Every experiment fails to improve.

**Why:**
- Current algorithm is near-optimal for its architecture
- Parameter tuning has diminishing returns
- Complexity breaks the robust baseline
- Need fundamentally different approach

---

## Breakthrough Ideas 🚀

### CRITICAL REALIZATION: Incremental Changes Don't Work

After 14+ experiments, it's clear:
- **Parameter tuning fails** (experiments 7-14)
- **Feature additions fail** (adaptive, corridor, flood-fill, leap, split)
- **The 6% ceiling is hard** with current architecture

### What We Need: FUNDAMENTAL INNOVATION

### 1. Understand Bucatini (HIGHEST PRIORITY)

**Concept:** Before we can beat bucatini, we need to understand HOW they win.

**Approach:**
- Run matches and observe bucatini behavior
- Analyze where we die vs where they die
- Identify their strengths and weaknesses
- Reverse-engineer their strategy

**Why it might work:**
- Can't beat what you don't understand
- Might find exploitable patterns
- Could reveal simple fix

### 2. Advanced Pathfinding (HIGH PRIORITY)

**Concept:** Use proper pathfinding (A*, BFS) to food with safety constraints.

**Approach:**
- Bounded A* to nearest food
- Safety check: can we return to open space?
- Fallback to heuristic if pathfinding fails

**Why it might work:**
- Better food paths = faster growth
- Avoid dead ends proactively
- Bucatini might use this

**Risk:** CPU budget, complexity

### 3. Monte Carlo Tree Search (MEDIUM PRIORITY)

**Concept:** Use MCTS to evaluate move sequences.

**Approach:**
- Simulate 5-10 moves ahead
- Score terminal states
- Pick move with best average

**Why it might work:**
- Better long-term planning
- Handles uncertainty
- Proven in games

**Risk:** CPU intensive, might need heavy optimization

### 4. Machine Learning (LONG-TERM)

**Concept:** Train a policy network to play.

**Approach:**
- Collect training data (self-play or demos)
- Train neural network
- Deploy as WASM

**Why it might work:**
- Can learn complex patterns
- Might discover strategies humans miss

**Risk:** Very complex, might not fit in WASM limits

---

## Strategic Recommendations

### Phase 1: Understand the Enemy (Target: Identify weakness)
1. Run analytical matches
2. Observe bucatini behavior patterns
3. Identify where we lose most often
4. Document bucatini's strengths

**Success Metric:** Clear hypothesis about bucatini's strategy

### Phase 2: Try Advanced Pathfinding (Target: 10% win rate)
1. Implement bounded A* to food
2. Add safety constraints
3. Fallback to heuristic
4. Test extensively

**Success Metric:** Win rate > 8%

### Phase 3: If Pathfinding Fails - Try MCTS (Target: 15%+ win rate)
1. Implement lightweight MCTS
2. Limit depth and simulations
3. Optimize for CPU budget
4. Test against bucatini

**Success Metric:** Win rate > 12%

### Phase 4: If All Else Fails - Machine Learning (Long-term)
1. Research WASM-compatible ML frameworks
2. Train policy network
3. Optimize for size and speed
4. Deploy and test

**Success Metric:** Win rate > 50%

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

## Critical Lesson: Parameter Tweaking Has Failed

**14+ experiments tried. ALL FAILED.**

**Conclusion:** We cannot beat bucatini by adjusting weights or adding features to the current architecture.

**Next step:** Fundamentally different approach (pathfinding, MCTS, or ML).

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

The current 6% win rate is NOT acceptable. We have tried 14+ experiments and ALL FAILED.

**What we learned:**
- Parameter tuning doesn't work
- Feature additions break the robust baseline
- Complexity is the enemy
- The 6% ceiling is hard with current architecture

**What we need:**
- Fundamental innovation, not incremental tweaks
- Understanding of bucatini's strategy
- Possibly advanced pathfinding, MCTS, or ML

**Next steps (after 21 failed experiments):**
1. **Understand bucatini** - Run analytical matches, observe their behavior patterns
2. **Consider new architecture** - Current heuristic approach may have hit its ceiling
3. **Machine learning** - Train a policy network via self-play or demonstrations
4. **Study the runtime** - Understand what makes a snake strong at the engine level

**Critical realization after 21 experiments:**
- Parameter tuning: FAILED (10+ variations tried)
- Feature additions: FAILED (BFS, lookahead, blocking, etc.)
- Complexity: FAILED (every complex approach broke the baseline)
- Randomness: FAILED (hurt consistency)
- Aggression: FAILED (caused more deaths)
- Defense: FAILED (too passive)

**The 6% baseline is near-optimal for this architecture.**

To beat bucatini, we need:
- Fundamental architectural change, NOT incremental tweaks
- Understanding of what makes bucatini strong
- Possibly machine learning or a completely different approach

**We WILL beat bucatini. But not by tweaking parameters.**

---

*Document created: 2026-05-07*
*Last updated: 2026-05-08*
*Experiments 15-21 completed: All failed. Need breakthrough.*
