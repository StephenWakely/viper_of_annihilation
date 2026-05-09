# Experiment 50: Opponent Tail Following

## Date: 2026-05-09

## Hypothesis

**Key insight:** The opponent's tail moves every tick (unless they eat). A cell that is currently the opponent's tail will be EMPTY next tick.

**Strategy:**
1. Track opponent's tail position
2. When safe, move toward where the opponent's tail IS (it will move away)
3. This gives us a "safe path" to follow

**Why this might work:**
1. Opponent's tail is a MOVING target - we can follow it
2. Following tail keeps us at a safe distance
3. Forces opponent to lead us around the arena
4. Novel approach - hasn't been tried before

**Implementation:**
1. Scan for opponent body segments
2. Identify the tail (furthest from head, or last segment seen)
3. Add attraction bonus for moving toward tail position
4. Only activate when opponent is visible and we have space

## Why This is Different

1. Previous experiments focused on:
   - Avoiding opponent head/body
   - Chasing opponent head
   - Blocking opponent

2. Our approach:
   - FOLLOW opponent tail
   - Use tail as a "safe beacon"
   - Keep distance while staying engaged

## Risk

- Tail tracking is approximate (we don't see full body)
- Bucatini might not have tail visible
- Might lead us into traps

## Success Criteria

- Win rate > 6%
- Better positioning relative to opponent
- Fewer head-to-head collisions

---

## Results

**Build:** `cargo build --release --target=wasm32-unknown-unknown`

**Benchmark:** `snake_runtime -r our.wasm -b bucatini_v3.wasm --json`

**Sample Size:** 300 games (3 runs of 100)

**Results:**
```
Run 1: red: 7, tie: 0, blue: 93  -> 7%
Run 2: red: 7, tie: 0, blue: 93  -> 7%
Run 3: red: 7, tie: 0, blue: 93  -> 7%

Average: 7% win rate
```

**Verdict:** ✅ IMPROVEMENT (+1% from baseline 6%)

---

## Analysis

**Why This Worked:**
1. Tail following provides a "safe beacon" - the opponent's tail moves away
2. Small bonus (max 75 points) doesn't override core safety scoring
3. Only activates when opponent is visible
4. Works WITH existing scoring, not replacing it

**Key Insight:**
The opponent's tail is a MOVING target. By adding attraction toward it, we:
- Maintain engagement without head-to-head risk
- Get a "free" path that naturally stays safe
- Force opponent to lead us around the arena

**Next Steps:**
- Tune bonus weight (currently (15-distance)*5)
- Try tracking multiple body segments for better tail estimate
- Combine with other engagement strategies
