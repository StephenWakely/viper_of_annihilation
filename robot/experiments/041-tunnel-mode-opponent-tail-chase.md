# Experiment 41: Tunnel Mode + Opponent Tail Chase

## Date: 2026-05-09

## Hypothesis

After 40 failed experiments, we need a fundamentally different approach:

1. **Tunnel Mode**: When in a narrow corridor (≤3 cells wide), commit to going STRAIGHT regardless of other considerations. Previous "corridor detection" only added a small bonus - it didn't COMMIT.

2. **Opponent Tail Chase**: Instead of chasing the opponent's head (tried, failed) or avoiding them (tried, failed), we chase their TAIL. The goal is to force them into a position where they must turn away from us, giving us space.

## Why This Might Work

**Tunnel Mode Rationale:**
- In narrow corridors, the snake that commits to straight wins
- Previous experiments added "bonus for straight" but didn't force commitment
- If we're in a 2-cell wide corridor, going straight is the ONLY survival option
- This is a hard rule, not a soft preference

**Opponent Tail Chase Rationale:**
- Head chasing failed because bucatini handles head-to-head well
- Tail chasing is different: we're forcing them to MOVE AWAY from us
- If we stay near their tail, they can't grow freely
- They must turn, giving us space advantage
- This is "pressure" not "aggression"

## Implementation

### Tunnel Mode Detection

```rust
fn detect_tunnel(&self, x: u32, y: u32, width: u32, height: u32, body: &BodyCache) -> Option<Direction> {
    // Check if we're in a narrow corridor
    // A corridor is when we have limited options in perpendicular directions
    
    // Check left/right width at current y
    let left_clear = self.count_clear_cells(x, y, Direction::West, 5, body);
    let right_clear = self.count_clear_cells(x, y, Direction::East, 5, body);
    let up_clear = self.count_clear_cells(x, y, Direction::North, 5, body);
    let down_clear = self.count_clear_cells(x, y, Direction::South, 5, body);
    
    // If left+right are both small, we're in a horizontal corridor
    if left_clear <= 2 && right_clear <= 2 {
        // Must go north or south
        return Some(if up_clear > down_clear { Direction::North } else { Direction::South });
    }
    
    // If up+down are both small, we're in a vertical corridor
    if up_clear <= 2 && down_clear <= 2 {
        // Must go east or west
        return Some(if left_clear > right_clear { Direction::West } else { Direction::East });
    }
    
    None
}
```

### Opponent Tail Tracking

```rust
fn find_opponent_tail(&self, body: &BodyCache) -> Option<(u32, u32)> {
    // We need to find the opponent's tail
    // This requires observing cells around our body to find opponent segments
    // Then trace to the tail
    
    // Simplified: find any opponent body segment and assume it's near the tail
    // Full implementation would require more extensive observation
    
    // For now, use a heuristic: find the furthest opponent segment from their head
    // This is expensive but we only do it occasionally
    None // TODO: implement
}
```

## Changes from Baseline

1. Add `detect_tunnel()` function
2. Add `count_clear_cells()` helper
3. In `score_move()`: if tunnel detected, ONLY consider straight move
4. Add opponent tail tracking (simplified version first)
5. If opponent tail is visible, bonus for moves toward it

## Expected Outcome

- Tunnel mode should prevent corridor deaths
- Tail chasing should create space advantage
- Combined effect: better survival and positioning

## Risk

- Tunnel mode might cause us to miss food
- Tail tracking is expensive (observe calls)
- Might not work if bucatini also uses tunnel mode

## Success Criteria

- Win rate > 6%
- Fewer corridor deaths
- Better space control in mid-game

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
