# Experiment 42: Safe Random Moves

## Date: 2026-05-09

## Hypothesis

After 40+ failed deterministic experiments, what if the issue is PREDICTABILITY? 

Bucatini might be exploiting our deterministic behavior. By introducing RANDOMNESS among SAFE moves, we break any patterns bucatini might be exploiting.

**Key insight:** Previous "randomness" experiments (37) failed because they added randomness to UNSAFE moves. This experiment only randomizes among VALID, SAFE moves.

## Why This Might Work

1. **Breaks opponent prediction:** If bucatini predicts our moves, randomness defeats this
2. **Still safe:** We only choose from moves that pass all safety checks
3. **Simple:** No complex scoring, just pick random safe move
4. **Unexplored:** Previous randomness was "controlled chaos" - this is "safe randomness"

## Implementation

Instead of scoring moves and picking the best:
1. Find ALL valid, safe moves (no walls, no bodies)
2. Pick ONE at random using SDK's rand()
3. Move there

Safety checks remain the same:
- Wall avoidance
- Body avoidance
- Opponent avoidance
- Emergency wall collision handling

## Risk

- Might make suboptimal moves
- Could miss food opportunities
- Might die faster in some situations

## Success Criteria

- Win rate > 6%
- Survival time similar to baseline
- Less predictable movement patterns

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
