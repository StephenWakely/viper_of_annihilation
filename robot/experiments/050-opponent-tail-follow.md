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

## Results (to be filled after testing)

**Build:** `cargo build --release --target=wasm32-unknown-unknown`

**Benchmark:** `snake_runtime -r our.wasm -b bucatini_v3.wasm --json`

**Sample Size:** 100 games

**Results:**
```
red: X
tie: Y
blue: Z
win_rate: X/(X+Y+Z) = Z%
```

**Verdict:** [ ] Improvement  [ ] No Change  [ ] Regression
