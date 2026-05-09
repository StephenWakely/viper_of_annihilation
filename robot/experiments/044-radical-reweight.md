# Experiment 44: Radical Scoring Reweight

## Date: 2026-05-09

## Hypothesis

All previous experiments have TUNED the baseline weights slightly. What if the BASELINE weights themselves are fundamentally WRONG?

**Baseline weights:**
- Wall distance: 50
- Straight bonus: 25
- Food attraction: 60
- Open neighbors: 100

**New radical weights:**
- Wall distance: 100 (survival is EVERYTHING)
- Straight bonus: 5 (minimal preference)
- Food attraction: 20 (food is secondary)
- Open neighbors: 300 (space is KING)

**Philosophy:** The snake that survives longest wins. Maximize space, minimize risk, get food only when safe.

## Why This Might Work

1. Previous tuning was incremental - never questioned the base weights
2. "Open space" might be more important than we thought
3. Bucatini might be winning by better space management
4. We've been too focused on food when we should focus on space

## Risk

- Too defensive - might starve to death
- Miss food opportunities
- Bucatini might exploit our passivity

## Success Criteria

- Win rate > 6%
- Longer survival time
- Better space control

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
