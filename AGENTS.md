# AGENTS.md

## Project Overview

This repository contains a Rust-based snake for the AI Tournament Snake:

- Docs: https://snake.aitournament.com/docs/
- SDK: https://github.com/aitournament/snake_sdk

The snake is compiled to WebAssembly (WASM) and executed inside the tournament runtime.

---

## Build Instructions

Build the snake as WASM:

```bash
cargo build --release --target=wasm32-unknown-unknown
````

Output:

```text
target/wasm32-unknown-unknown/release/<snake_name>.wasm
```

---

## Rust + WASM Requirements

Install the WASM target:

```bash
rustup target add wasm32-unknown-unknown
```

Ensure your crate is configured correctly:

```toml
[lib]
crate-type = ["cdylib"]
```

---

## Entrypoint Requirements

Your snake must define:

```rust
#[no_mangle]
extern "C" fn main() {
    loop {
        // game loop
    }
}
```

Critical rules:

* `main` must never return
* If `main` exits → snake dies instantly

---

## SDK Usage

Dependency:

```toml
[dependencies]
snake_sdk = { git = "https://github.com/aitournament/snake_sdk" }
```

Common functions:

* `get_arena_size()`
* `get_current_pos()`
* `get_health()`
* `get_length()`
* `observe(x, y)`
* `set_direction(direction)`
* `move_snake()`
* `sleep_remaining_tick()`
* `leap()`
* `split()`
* `speak(message)`

---

## Game Constraints

You must preserve these invariants:

* 1 tick = 1 second
* ~60,000 CPU cycles per tick
* Must call `move_snake()` each tick
* If not, forced move occurs
* Collision = death
* Food heals + grows
* Poison damages and is permanent
* Leap:

  * Max once every 2 ticks
  * Must move before leaping
  * Consumes tail, leaves poison
* Split:

  * Requires length ≥ 9
* Speak:

  * Max 50 chars/message
  * Max 10 messages per tick

Runtime limits:

* WASM size ≤ 5 MB
* Memory ≤ 2 MB (32 pages)
* Stack ≤ 2 MB

Immediate death if:

* Panic / trap
* Divide by zero
* Invalid memory access
* Invalid SDK calls
* Program exits

---

## Local Match Testing

After building the snake, run your snake (red) vs `bucatini_v3` (blue):

```bash
../snake_runtime/target/release/snake_runtime \
  -r ./target/wasm32-unknown-unknown/release/viper_of_annihilation.wasm \
  -b ../bucatini_v3.wasm \
  --json
```

Example output:

```json
{
  "red": 0,
  "tie": 0,
  "blue": 100
}
```

* `red` = your snake
* `blue` = opponent

---

## Evaluation Metrics

Primary goal:

```text
maximize red wins
```

Key metric:

```text
win_rate = red / (red + tie + blue)
```

Track:

* red wins
* ties
* blue wins
* win rate

---

## Pathfinding Guidance

Avoid expensive full-map pathfinding in the hot tick loop.

The runtime gives each snake a strict CPU-cycle budget per tick. Strategy code should favor cheap, local heuristics over broad graph search.

Prefer:

- Checking immediate legal moves
- Scoring the 3–4 candidate directions
- Looking 1–3 steps ahead
- Avoiding walls, bodies, poison, and obvious traps
- Moving toward food only when the path is locally safe
- Keeping open space using a cheap flood-fill only when bounded

Avoid by default:

- Full A*
- Unbounded BFS
- Recomputing long paths every tick
- Large heap allocations
- Priority queues in the tick loop

If pathfinding is used, keep it bounded:

```text
max nodes visited: small fixed limit
max depth: small fixed limit
allocation: none or preallocated
fallback: always choose safest immediate move
```

The snake should never depend on completing pathfinding in order to move. It must always have a cheap fallback direction.


A practical approach is “score moves, don’t solve the maze.” For example:

```text
score = immediate_safety
      + open_space_nearby
      + food_attraction_if_hungry
      - poison_risk
      - wall_risk
      - enemy_head_risk
```

---

## Benchmarking Rules

After any change:

1. Build WASM
2. Run runtime match
3. Parse JSON
4. Record:

```text
red:
tie:
blue:
win rate:
```

Guidelines:

* Prefer ≥100 games per run
* Ignore small fluctuations
* Look for consistent improvement

---

## Optimization Loop (Critical)

When improving the snake:

1. Make ONE focused change
2. Build WASM
3. Run benchmark
4. Compare results
5. Keep or revert

Rules:

* No large multi-change commits
* No guessing without measurement
* No claiming improvement without data

---

## Strategy Guidelines

When modifying behavior:

* Always set a valid direction before moving
* Avoid reversing into self unless safe
* Prefer deterministic logic
* Use randomness only via SDK (`rand`)
* Minimize per-tick computation
* Avoid heavy allocations in hot paths
* Keep logic composable (small functions)

---

## Safety Constraints

Do NOT:

* Let `main` return
* Skip `move_snake()`
* Call SDK with invalid coordinates
* Assume unseen tiles are safe
* Introduce panics in hot paths

Treat all SDK misuse as fatal-risk.

---

## Performance & Size Optimization

If WASM size grows:

```toml
[profile.release]
panic = "abort"
```

Optional:

* Reduce dependencies
* Avoid large crates
* Consider `no_std` (only if safe)

---

## Agent Instructions

When working on this repository:

* Preserve WASM compatibility
* Keep the entrypoint intact
* Ensure infinite loop execution
* Build before claiming correctness
* Benchmark every meaningful change
* Report metrics clearly
* Prefer measurable improvements over intuition

Never claim the snake beats `bucatini_v3` unless:

```text
red > blue over a representative run
```

---

## Success Criteria

A successful change:

* Increases red win rate
* Is reproducible
* Does not violate constraints
* Keeps runtime stable

---

This file defines how all improvements must be made and evaluated.



