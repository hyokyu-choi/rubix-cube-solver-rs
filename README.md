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

## Cube Convention

### Piece Indexing

Positions are indexed in **clockwise order when viewed from above (`U`)** with **`F` facing the viewer** (bottom of the diagrams below). `D`-layer pieces sit directly beneath their corresponding `U`-layer indices.

#### Corner Pieces (`0..7`)

| Index | Piece | Faces (`0, 1, 2` CW) | Layer |
|-------|-------|----------------------|-------|
| `0` | **UFR** | U, R, F | U |
| `1` | **UFL** | U, F, L | U |
| `2` | **UBL** | U, L, B | U |
| `3` | **UBR** | U, B, R | U |
| `4` | **DFR** | D, F, R | D |
| `5` | **DFL** | D, L, F | D |
| `6` | **DBL** | D, B, L | D |
| `7` | **DBR** | D, R, B | D |

```text
Top-down view (F at bottom, B at top, L at left, R at right)

  U layer (0..3)          D layer (4..7)
  ┌─────┬─────┬─────┐     ┌─────┬─────┬─────┐
  │ 2   │     │   3 │     │ 6   │     │   7 │
  │ UBL │     │ UBR │     │ DBL │     │ DBR │
  ├─────┼─────┼─────┤     ├─────┼─────┼─────┤
  │     │  U  │     │     │     │  D  │     │
  ├─────┼─────┼─────┤     ├─────┼─────┼─────┤
  │ 1   │     │   0 │     │ 5   │     │   4 │
  │ UFL │     │ UFR │     │ DFL │     │ DFR │
  └─────┴─────┴─────┘     └─────┴─────┴─────┘
           F                       F
```

#### Edge Pieces (`0..11`)

| Index | Piece | Faces (primary, secondary) | Layer |
|-------|-------|----------------------------|-------|
| `0` | **UR** | U, R | U |
| `1` | **UF** | U, F | U |
| `2` | **UL** | U, L | U |
| `3` | **UB** | U, B | U |
| `4` | **DR** | D, R | D |
| `5` | **DF** | D, F | D |
| `6` | **DL** | D, L | D |
| `7` | **DB** | D, B | D |
| `8` | **FR** | F, R | E (middle) |
| `9` | **FL** | F, L | E (middle) |
| `10` | **BL** | B, L | E (middle) |
| `11` | **BR** | B, R | E (middle) |

```text
Top-down view (F at bottom, B at top, L at left, R at right)

  U layer (0..3)          E layer (8..11)         D layer (4..7)
  ┌─────┬─────┬─────┐     ┌─────┬─────┬─────┐     ┌─────┬─────┬─────┐
  │     │ 3 UB│     │     │10 BL│     │11 BR│     │     │ 7 DB│     │
  ├─────┼─────┼─────┤     ├─────┼─────┼─────┤     ├─────┼─────┼─────┤
  │ 2 UL│  U  │ 0 UR│     │  L  │     │  R  │     │ 6 DL│  D  │ 4 DR│
  ├─────┼─────┼─────┤     ├─────┼─────┼─────┤     ├─────┼─────┼─────┤
  │     │ 1 UF│     │     │ 9 FL│     │ 8 FR│     │     │ 5 DF│     │
  └─────┴─────┴─────┘     └─────┴─────┴─────┘     └─────┴─────┴─────┘
           F                       F                       F
```

### Orientation Rules

#### Corner Orientation (`c_orientation`)

Uses the **U/D reference axis** (`mod 3`). For each corner slot, face stickers are numbered `0, 1, 2` in **clockwise** order when looking at the corner from outside (see table above):

| Value | Meaning |
|-------|---------|
| `0` | U/D sticker is on the **U** or **D** face (oriented) |
| `1` | U/D sticker is twisted **clockwise** (1 step CW from U/D) |
| `2` | U/D sticker is twisted **counter-clockwise** (2 steps CW / 1 step CCW from U/D) |

Standard twist deltas on 90° clockwise face turns (by destination slot, `new_co[dest] = (old_co[src] + Δ) % 3`):
- **`U`, `D`**: no orientation change
- **`F`**: `0:+1, 1:+2, 4:+2, 5:+1`
- **`B`**: `2:+1, 3:+2, 6:+2, 7:+1`
- **`R`**: `0:+2, 3:+1, 4:+1, 7:+2`
- **`L`**: `1:+1, 2:+2, 5:+2, 6:+1`

> **Note:** In the current `src/core.rs` implementation, `f()` follows the table above, whereas `l()` and `b()` use the opposite `+1`/`+2` sign convention and `r()` currently swaps indices `4` and `7` (`4:+2, 7:+1` instead of `4:+1, 7:+2`, causing `R2` to leave `c_orientation = [1, 0, 0, 0, 0, 0, 0, 2]`). The exact per-move values currently implemented in `src/core.rs` are listed in the rotation table below.

#### Edge Orientation (`e_orientation`)

Uses the standard **`<U, D, R, L, F2, B2>` (ZZ / Heise / Kociemba)** edge orientation (`mod 2`):

- For **U/D-layer edges** (`0..7`), the reference sticker is the **U** or **D** sticker.
- For **E-slice edges** (`8..11`), the reference sticker is the **F** or **B** sticker.

| Value | Meaning |
|-------|---------|
| `0` | Oriented (reference sticker is on a U/D face for U/D slots, or an F/B face for E-slice slots; solvable using only `U, D, R, L, F2, B2`) |
| `1` | Flipped (`1 - eo`) |

Only quarter turns of **`F`** and **`B`** flip edge orientations; **`U`, `D`, `R`, `L`** (and half turns `F2`, `B2`) preserve them.

### Rotation Convention

Each base move (`U`, `D`, `R`, `L`, `F`, `B`) is a **90° clockwise turn when looking directly at that face**.
- **Prime** (`'`): 90° counter-clockwise (implemented as 3 clockwise turns)
- **Double** (`2`): 180° turn (implemented as 2 clockwise turns)

Permutation semantics: `a → b → c → d → a` means the piece at `a` moves to `b` (`new[b] = old[a]`).

| Move | Corner Cycle (`cp`) | Current `co` Δ (by dest, `src/core.rs`) | Edge Cycle (`ep`) | `eo` Flip |
|------|---------------------|------------------------------------------|-------------------|-----------|
| **`U`** | `0 → 1 → 2 → 3 → 0` (`UFR → UFL → UBL → UBR → UFR`) | none | `0 → 1 → 2 → 3 → 0` (`UR → UF → UL → UB → UR`) | none |
| **`D`** | `4 → 7 → 6 → 5 → 4` (`DFR → DBR → DBL → DFL → DFR`) | none | `4 → 7 → 6 → 5 → 4` (`DR → DB → DL → DF → DR`) | none |
| **`R`** | `0 → 3 → 7 → 4 → 0` (`UFR → UBR → DBR → DFR → UFR`) | `0:+2, 3:+1, 4:+2, 7:+1` | `0 → 11 → 4 → 8 → 0` (`UR → BR → DR → FR → UR`) | none |
| **`L`** | `1 → 5 → 6 → 2 → 1` (`UFL → DFL → DBL → UBL → UFL`) | `1:+2, 2:+1, 5:+1, 6:+2` | `2 → 9 → 6 → 10 → 2` (`UL → FL → DL → BL → UL`) | none |
| **`F`** | `0 → 4 → 5 → 1 → 0` (`UFR → DFR → DFL → UFL → UFR`) | `0:+1, 1:+2, 4:+2, 5:+1` | `1 → 8 → 5 → 9 → 1` (`UF → FR → DF → FL → UF`) | `1, 5, 8, 9` |
| **`B`** | `2 → 6 → 7 → 3 → 2` (`UBL → DBL → DBR → UBR → UBL`) | `2:+2, 3:+1, 6:+1, 7:+2` | `3 → 10 → 7 → 11 → 3` (`UB → BL → DB → BR → UB`) | `3, 7, 10, 11` |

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
| `apply_move()` | ✅ Done |
| `parse_formula()` | ✅ Done |
| `is_valid_rotate_string()` | ✅ Done |
| Scramble generator | 🚧 In progress |
| IDA\* solver (single solution) | 📋 Planned |
| Optimal multi-solution (bidirectional BFS) | 📋 Planned |
| Visualization (CLI / WebAssembly) | 📋 Planned |
| Heise solver (blockbuilding, no algorithms) | 📋 Planned |
| Other blockbuilding methods solver | 📋 Planned |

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
