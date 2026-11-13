# 🧊 rubix-cube-solver

A Rubik's Cube solver implemented in Rust.

## Overview

This project encodes a Rubik's Cube as a combination of **8 corner pieces** and **12 edge pieces**, each tracked by their permutation (position) and orientation. The long-term goal is a full solver pipeline — from arbitrary scramble to solution — with multiple solving strategies including the algorithm-free **Heise method**.

## Data Structure

The cube state is represented by four arrays in [`CubeState`](src/core.rs):

```
c_orientation: [u8; 8]   // Corner orientation (0, 1, or 2) — sum must be divisible by 3
c_permutation: [u8; 8]   // Corner position (0..7)
e_orientation: [u8; 12]  // Edge orientation (0 or 1)       — sum must be even
e_permutation: [u8; 12]  // Edge position (0..11)
```

A state is **valid** when all three conditions hold:
- Sum of `c_orientation` is divisible by 3
- Sum of `e_orientation` is even
- Corner parity equals edge parity

## Architecture

```
src/
├── main.rs    # Entry point
└── core.rs    # Core cube logic
```

### Traits

| Trait | Description |
|-------|-------------|
| `CubeOperator` | Low-level face rotation methods (`r`, `l`, `u`, `d`, `f`, `b`) and validity checks |
| `CubeInterface` | High-level string-based interface (`parse_formula`, `apply_move`, `apply_rotate_string`) |

### Move Notation

Standard WCA notation is supported via the `CubeMove` enum:

```
U, U2, U'   D, D2, D'
R, R2, R'   L, L2, L'
F, F2, F'   B, B2, B'
```

## Usage

```rust
use cube_solver::core::{CubeState, CubeOperator, CubeInterface};

// Create a solved cube
let mut cube = CubeState::new();

// Apply individual moves via method chaining
cube.r().u().r_prime().u_prime();

// Apply a formula string (once CubeInterface is implemented)
cube.apply_rotate_string("R U R' U'").unwrap();

// Solve from a scramble (Phase 1 goal)
let solver = IdaStar::new();
let solution: Vec<CubeMove> = solver.solve(&cube)?;

// Find top-K solutions by move count (Phase 2 goal)
let solutions = solver.solve_top_k(&cube, 5);
```

## Implementation Status

| Component | Status |
|-----------|--------|
| `CubeState` data structure | ✅ Done |
| `CubeMove` enum (18 moves) | ✅ Done |
| Face rotations: R, L, U, D, F, B | ✅ Done |
| Validity checks (`is_valid_state`) | ✅ Done |
| `apply_move()` | 🚧 In progress |
| `parse_formula()` | 🚧 In progress |
| `is_valid_rotate_string()` | 🚧 In progress |
| Scramble generator | 📋 Planned |
| IDA\* solver (single solution) | 📋 Planned |
| Optimal multi-solution (bidirectional BFS) | 📋 Planned |
| Visualization (CLI / WebAssembly) | 📋 Planned |
| Heise solver (blockbuilding, no algorithms) | 📋 Planned |
| CFOP / Roux solver | 📋 Planned |

## Development Roadmap

### Phase 1 — Single Solution from Scramble

Goal: Given any scrambled state, find one valid solution.

1. Implement `apply_move()` — dispatch `CubeMove` to rotation methods including prime and double turns
2. Implement `parse_formula()` — parse `"R U R' U'"` strings into `Vec<CubeMove>`
3. Implement `is_valid_rotate_string()` — validate notation before parsing
4. Write unit tests — verify each move followed by its inverse returns to the solved state
5. Implement `CubeState::scramble(n)` — apply n random moves
6. Implement **IDA\*** solver — iterative deepening A\* with admissible heuristic (pattern databases)

### Phase 2 — Multiple Solutions, Fewest Moves First

Goal: Find several solutions and rank them by move count.

- **Bidirectional BFS** — search forward from scramble, backward from solved state
- Enumerate all solutions at the same depth, deduplicate, sort by length
- API: `solver.solve_top_k(&cube, k: usize) -> Vec<Vec<CubeMove>>`

### Phase 3a — Heise Solver + Visualization

Goal: Implement the Heise method and visualize the solve.

The **Heise method** (by Ryan Heise) solves the cube with **no memorized algorithms** — pure blockbuilding and intuition. Commonly used in Fewest Move Competitions (FMC), typically achieving solutions under 30–40 moves.

| Step | Description | Key Insight |
|------|-------------|-------------|
| 1 | Build four 1×2×2 blocks (pseudo blockbuilding allowed) | Color mismatch OK; target: corner + 2 adjacent edges |
| 2 | Join two blocks + orient all last-layer edges (→ F2L-1) | Drive all `e_orientation` values to 0 |
| 3 | Solve remaining edges + 2 corners (3 corners left) | Intuitive pairing + commutators |
| 4 | Solve last 3 corners via 3-cycle commutator `[A,B] = ABA⁻¹B⁻¹` | Single hard-coded commutator |

Visualization options:
- **CLI**: 6-face unfolded diagram with ANSI color
- **Web**: Rust → WebAssembly + 3D rendering with step-by-step animation

### Phase 3b — CFOP / Roux Solver

Goal: Implement human-style layer-by-layer and blockbuilding solvers.

- **CFOP**: Cross → F2L → OLL (57 cases) → PLL (21 cases), using pattern-matching lookup tables
- **Roux**: Left Block → Right Block → CMLL → LSE

## Running

```bash
cargo run
cargo test
```

## License

MIT
