# Verity Calculator

Native Rust desktop application (built with `eframe` / `egui`) for solving the **Destiny 2 — Salvation's Edge (Verity)** dissection encounter.

Rewritten from the original web calculator into a standalone `.exe`.

---

## Features

- **2D Inside Selection:** Pick the first two inside shapes (`Circle`, `Triangle`, `Square`) from left to right; the third is inferred automatically.
- **3D Outside Selection:** Pick the first two outside 3D shapes (`Sphere`, `Pyramid`, `Cube`, `Cone`, `Cylinder`, `Prism`) from left to right, or enable **"First two 3D shapes are identical"** (`1&2` badge).
- **Minimal Swap Solver (BFS):** Computes the shortest sequence of **Excise** swaps and displays each step with text instructions and a visual `LEFT` / `MID` / `RIGHT` diagram.
- **Invariant Validation:** Detects impossible initial setups (e.g., more than 2 copies of the same 2D symbol across statues, since the room always contains 2 Circles, 2 Squares, and 2 Triangles total).

---

## Usage

1. Under **Select first two 2D shapes**, click the leftmost (`1`) and middle (`2`) inside shapes.
2. Under **Select first two 3D shapes**, click the leftmost (`1`) and middle (`2`) outside 3D solids (or toggle **First two 3D shapes are identical** and pick one solid as `1&2`).
3. Read the generated **Solution** steps (`1..N`) and perform each pair of swaps on `LEFT`, `MID`, and `RIGHT`.
4. Use **Reset** to clear its selection.

---

## Project Structure

```text
├── assets/         
├── build.rs        
├── Cargo.toml      
├── Cargo.lock      
    ├── main.rs     
    ├── solver.rs   
    └── app.rs      
```

---

## Credits

- Original web calculator by [yugnar](https://github.com/yugnar)
- Dissection algorithm by [u/swegmesterflex](https://www.reddit.com/user/swegmesterflex/)
