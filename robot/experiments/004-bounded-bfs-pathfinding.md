# Experiment 004: Bounded BFS Pathfinding to Food

## Date
2026-05-08

## Previous Win Rate
6% (6 wins / 100 games)

## Hypothesis
Our current heuristic-based move scoring only looks 1-2 steps ahead, which may lead us into dead ends or suboptimal paths. Bucatini likely uses proper pathfinding (BFS/A*) to find optimal paths to food while avoiding traps.

By implementing bounded BFS pathfinding:
1. We find the actual shortest path to nearest food
2. Validate the path doesn't lead to traps
3. Follow the path step by step
4. Fallback to heuristic if pathfinding fails

Expected improvement: 6% → 10-15%

## Approach

### Bounded BFS Algorithm
1. Find nearest food using BFS (bounded to 50 cells)
2. If food found, trace back the path
3. Validate: after following path, do we have enough open space?
4. Return first step of validated path
5. Fallback to existing heuristic if:
   - No path found within bounds
   - Path leads to trap
   - BFS exceeds CPU budget

### Key Parameters
- Max BFS nodes: 50 (CPU budget constraint)
- Safety check: flood-fill from path end, need ≥8 accessible cells
- Fallback: existing heuristic scoring

## Implementation Details

### Data Structures
```rust
struct BfsNode {
    x: u32,
    y: u32,
    parent_idx: Option<usize>,
}
```

### Algorithm Flow
```
1. Scan for nearest food (existing scan_food_nearby)
2. If food found:
   a. Run bounded BFS from head to food
   b. If path found:
      - Validate path safety
      - Return first step
   c. If no path or unsafe:
      - Fallback to heuristic
3. If no food found:
   - Use heuristic (survival mode)
```

## Testing
- Build: `cargo build --release --target=wasm32-unknown-unknown`
- Benchmark: `snake_runtime -r our.wasm -b bucatini_v3.wasm --json -g 100`
- Success metric: Win rate ≥ 8%

## Risks
1. BFS might exceed CPU budget (60k cycles/tick)
2. Path validation might be too conservative
3. Complexity might introduce bugs

## Mitigation
1. Hard limit on BFS iterations (50 nodes)
2. Simple flood-fill for validation (also bounded)
3. Extensive testing with fallback

## Results
[TBD after running experiment]

## Conclusion
[TBD]
