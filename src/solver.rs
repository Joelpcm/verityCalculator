//! Solver algorithms for the Destiny 2 Salvation's Edge (Verity) encounter.
//!
//! Encounter rules modeled by this module:
//! - Three statues stand left-to-right (`LEFT`, `MID`, `RIGHT`).
//! - Each statue holds one unique 2D inside shape (`Circle`, `Square`, `Triangle`).
//! - Each outside statue displays a 3D solid composed of two 2D shapes. Across all
//!   three outside statues there are always exactly 2 circles, 2 squares, and
//!   2 triangles (6 symbols in total).
//! - To solve dissection, each outside statue must hold the two 2D symbols that
//!   do **not** match its own inside 2D shape.
//! - Each dissection step excises one 2D symbol from two different statues and
//!   swaps them. [`solve`] uses Breadth-First Search (BFS) to find the shortest
//!   valid sequence of swaps.

use std::collections::{HashSet, VecDeque};

/// The three 2D inside shapes used in Salvation's Edge (Verity).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Shape2D {
    Circle,
    Square,
    Triangle,
}

impl Shape2D {
    /// Display order matching the original calculator buttons (`Circle`, `Triangle`, `Square`).
    pub const BUTTON_ORDER: [Shape2D; 3] = [Shape2D::Circle, Shape2D::Triangle, Shape2D::Square];

    /// Canonical order indexed by `shape as usize` (`Circle = 0`, `Square = 1`, `Triangle = 2`).
    pub const ALL: [Shape2D; 3] = [Shape2D::Circle, Shape2D::Square, Shape2D::Triangle];

    /// Uppercase display label used in step instructions and tooltips.
    pub fn label(self) -> &'static str {
        match self {
            Shape2D::Circle => "CIRCLE",
            Shape2D::Square => "SQUARE",
            Shape2D::Triangle => "TRIANGLE",
        }
    }

    /// Target 3D dissection components required for a statue holding this inside 2D shape:
    /// each outside statue must hold the two shapes that do NOT match its inside shape.
    pub fn target_dissection(self) -> [Shape2D; 2] {
        match self {
            Shape2D::Circle => sorted_pair(Shape2D::Square, Shape2D::Triangle),
            Shape2D::Square => sorted_pair(Shape2D::Circle, Shape2D::Triangle),
            Shape2D::Triangle => sorted_pair(Shape2D::Circle, Shape2D::Square),
        }
    }
}

/// The six 3D outside shapes composed of pairs of 2D symbols.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Shape3D {
    /// Circle + Circle.
    Sphere,
    /// Triangle + Triangle.
    Pyramid,
    /// Square + Square.
    Cube,
    /// Circle + Triangle.
    Cone,
    /// Circle + Square.
    Cylinder,
    /// Square + Triangle.
    Prism,
}

impl Shape3D {
    /// Top row of 3D buttons (the three pure/double shapes).
    pub const ROW1: [Shape3D; 3] = [Shape3D::Sphere, Shape3D::Pyramid, Shape3D::Cube];

    /// Bottom row of 3D buttons (the three mixed shapes).
    pub const ROW2: [Shape3D; 3] = [Shape3D::Cone, Shape3D::Cylinder, Shape3D::Prism];

    /// Human-readable name shown in tooltips.
    pub fn display_name(self) -> &'static str {
        match self {
            Shape3D::Sphere => "Sphere",
            Shape3D::Pyramid => "Pyramid",
            Shape3D::Cube => "Cube",
            Shape3D::Cone => "Cone",
            Shape3D::Cylinder => "Cylinder",
            Shape3D::Prism => "Prism",
        }
    }

    /// Returns the canonical (sorted) pair of 2D shapes making up this 3D solid.
    pub fn components(self) -> [Shape2D; 2] {
        match self {
            Shape3D::Sphere => [Shape2D::Circle, Shape2D::Circle],
            Shape3D::Cylinder => sorted_pair(Shape2D::Circle, Shape2D::Square),
            Shape3D::Cone => sorted_pair(Shape2D::Circle, Shape2D::Triangle),
            Shape3D::Cube => [Shape2D::Square, Shape2D::Square],
            Shape3D::Prism => sorted_pair(Shape2D::Square, Shape2D::Triangle),
            Shape3D::Pyramid => [Shape2D::Triangle, Shape2D::Triangle],
        }
    }
}

/// Statue slot from left to right in the encounter room.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Position {
    Left = 0,
    Mid = 1,
    Right = 2,
}

impl Position {
    /// All statue positions ordered from left to right.
    pub const ALL: [Position; 3] = [Position::Left, Position::Mid, Position::Right];

    /// Uppercase position label used in step instructions and slot captions.
    pub fn label(self) -> &'static str {
        match self {
            Position::Left => "LEFT",
            Position::Mid => "MID",
            Position::Right => "RIGHT",
        }
    }

    fn index(self) -> usize {
        self as usize
    }
}

/// A single dissection swap: excise `first_shape` from `first_pos` and `second_shape` from `second_pos`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SwapStep {
    pub first_pos: Position,
    pub first_shape: Shape2D,
    pub second_pos: Position,
    pub second_shape: Shape2D,
}

impl SwapStep {
    /// Returns the shape excised at `pos`, if `pos` participates in this swap.
    pub fn shape_at(&self, pos: Position) -> Option<Shape2D> {
        if pos == self.first_pos {
            Some(self.first_shape)
        } else if pos == self.second_pos {
            Some(self.second_shape)
        } else {
            None
        }
    }
}

/// Result of running the Verity dissection solver.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SolveOutcome {
    /// Ordered minimal list of dissection swaps to reach the solved state.
    Solved(Vec<SwapStep>),
    /// Initial outside 3D shapes already satisfy every inside 2D target.
    AlreadySolved,
    /// Input shapes violate encounter invariants (e.g. duplicate 2D shapes or >2 of one symbol).
    InvalidConditions(String),
}

/// Canonical board state: sorted pair of 2D symbols on `[Left, Mid, Right]`.
///
/// Keeping each pair sorted guarantees that `[Circle, Square]` and `[Square, Circle]`
/// hash and compare identically in the BFS visited set.
type State = [[Shape2D; 2]; 3];

/// Returns `[a, b]` ordered according to `Shape2D`'s derived `Ord`.
fn sorted_pair(a: Shape2D, b: Shape2D) -> [Shape2D; 2] {
    if a <= b { [a, b] } else { [b, a] }
}

/// Removes one occurrence of `remove` from `pair`, inserts `insert`, and re-sorts.
/// Returns `None` if `pair` does not contain `remove`.
fn replace_one(pair: [Shape2D; 2], remove: Shape2D, insert: Shape2D) -> Option<[Shape2D; 2]> {
    if pair[0] == remove {
        Some(sorted_pair(insert, pair[1]))
    } else if pair[1] == remove {
        Some(sorted_pair(pair[0], insert))
    } else {
        None
    }
}

/// Applies `step` to `state`, returning the updated board state if the swap is legal.
///
/// Swapping between the same statue or swapping two identical 2D symbols is invalid.
fn apply_swap(state: State, step: SwapStep) -> Option<State> {
    if step.first_pos == step.second_pos || step.first_shape == step.second_shape {
        return None;
    }
    let i = step.first_pos.index();
    let j = step.second_pos.index();
    let new_i = replace_one(state[i], step.first_shape, step.second_shape)?;
    let new_j = replace_one(state[j], step.second_shape, step.first_shape)?;

    let mut next = state;
    next[i] = new_i;
    next[j] = new_j;
    Some(next)
}

/// Infers the 3rd inside 2D shape and 3rd outside 3D components, then runs BFS to find
/// the shortest sequence of excise swaps to reach the solved dissection state.
pub fn solve(
    first_2d: Shape2D,
    second_2d: Shape2D,
    first_3d: Shape3D,
    second_3d: Shape3D,
) -> SolveOutcome {
    // Each of the 3 inside statues must hold a distinct 2D shape.
    if first_2d == second_2d {
        return SolveOutcome::InvalidConditions(
            "The first two 2D shapes must be different.".to_string(),
        );
    }

    // With two distinct 2D shapes known, the third inside shape is uniquely fixed.
    let third_2d = Shape2D::ALL
        .into_iter()
        .find(|&s| s != first_2d && s != second_2d)
        .expect("Three distinct 2D shapes always leave one remaining");

    let c1 = first_3d.components();
    let c2 = second_3d.components();

    // Count how many times each 2D symbol appears across the first two 3D solids.
    // Because the full room has exactly 2 copies of each symbol, any count > 2 is impossible.
    let mut counts = [0usize; 3]; // Indexed by Shape2D: Circle, Square, Triangle
    for shape in c1.into_iter().chain(c2) {
        counts[shape as usize] += 1;
    }

    for (idx, &count) in counts.iter().enumerate() {
        if count > 2 {
            let over_shape = Shape2D::ALL[idx];
            return SolveOutcome::InvalidConditions(format!(
                "Invalid 3D combination: too many {} symbols ({count}/2 max across statues).",
                over_shape.label()
            ));
        }
    }

    // Reconstruct the 3rd statue's 2D components from the remaining symbol counts.
    let mut remaining = Vec::with_capacity(2);
    for shape in Shape2D::ALL {
        let missing = 2 - counts[shape as usize];
        for _ in 0..missing {
            remaining.push(shape);
        }
    }
    debug_assert_eq!(remaining.len(), 2);
    let c3 = sorted_pair(remaining[0], remaining[1]);

    let initial: State = [c1, c2, c3];
    let target: State = [
        first_2d.target_dissection(),
        second_2d.target_dissection(),
        third_2d.target_dissection(),
    ];

    if initial == target {
        return SolveOutcome::AlreadySolved;
    }

    // Enumerate all unordered statue pairs and ordered distinct symbol pairs to swap.
    const POS_PAIRS: [(Position, Position); 3] = [
        (Position::Left, Position::Mid),
        (Position::Left, Position::Right),
        (Position::Mid, Position::Right),
    ];
    const SHAPE_PAIRS: [(Shape2D, Shape2D); 6] = [
        (Shape2D::Circle, Shape2D::Triangle),
        (Shape2D::Circle, Shape2D::Square),
        (Shape2D::Triangle, Shape2D::Circle),
        (Shape2D::Square, Shape2D::Circle),
        (Shape2D::Square, Shape2D::Triangle),
        (Shape2D::Triangle, Shape2D::Square),
    ];

    // Standard BFS guarantees the first path reaching `target` has minimum swap count.
    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();
    visited.insert(initial);
    queue.push_back((initial, Vec::<SwapStep>::new()));

    while let Some((state, path)) = queue.pop_front() {
        for (first_pos, second_pos) in POS_PAIRS {
            for (first_shape, second_shape) in SHAPE_PAIRS {
                let step = SwapStep {
                    first_pos,
                    first_shape,
                    second_pos,
                    second_shape,
                };
                let Some(next) = apply_swap(state, step) else {
                    continue;
                };
                if next == target {
                    let mut final_path = path;
                    final_path.push(step);
                    return SolveOutcome::Solved(final_path);
                }
                if visited.insert(next) {
                    let mut next_path = path.clone();
                    next_path.push(step);
                    queue.push_back((next, next_path));
                }
            }
        }
    }

    SolveOutcome::InvalidConditions("No valid dissection sequence found.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count_symbols(a: Shape3D, b: Shape3D) -> [usize; 3] {
        let mut counts = [0usize; 3];
        for s in a.components().into_iter().chain(b.components()) {
            counts[s as usize] += 1;
        }
        counts
    }

    #[test]
    fn already_solved_case() {
        // Inside: Circle, Square, Triangle -> Targets: Prism (ST), Cone (CT), Cylinder (CS)
        let outcome = solve(
            Shape2D::Circle,
            Shape2D::Square,
            Shape3D::Prism,
            Shape3D::Cone,
        );
        assert_eq!(outcome, SolveOutcome::AlreadySolved);
    }

    #[test]
    fn pure_shapes_need_two_or_three_swaps_and_reach_target() {
        // Inside: Circle, Triangle, Square
        // Outside: Sphere (CC), Pyramid (TT), Cube (SS)
        let outcome = solve(
            Shape2D::Circle,
            Shape2D::Triangle,
            Shape3D::Sphere,
            Shape3D::Pyramid,
        );
        let SolveOutcome::Solved(steps) = outcome else {
            panic!("Expected Solved, got {outcome:?}");
        };
        assert_eq!(steps.len(), 3);

        let mut state = [
            Shape3D::Sphere.components(),
            Shape3D::Pyramid.components(),
            Shape3D::Cube.components(),
        ];
        for step in steps {
            state = apply_swap(state, step).expect("Returned step must be valid");
        }
        assert_eq!(
            state,
            [
                Shape2D::Circle.target_dissection(),
                Shape2D::Triangle.target_dissection(),
                Shape2D::Square.target_dissection(),
            ]
        );
    }

    #[test]
    fn impossible_duplicate_sphere_reports_invalid() {
        let outcome = solve(
            Shape2D::Circle,
            Shape2D::Square,
            Shape3D::Sphere,
            Shape3D::Sphere,
        );
        assert!(matches!(outcome, SolveOutcome::InvalidConditions(_)));
    }

    #[test]
    fn exhaustive_valid_inputs_solve_and_verify() {
        let all_3d = [
            Shape3D::Sphere,
            Shape3D::Pyramid,
            Shape3D::Cube,
            Shape3D::Cone,
            Shape3D::Cylinder,
            Shape3D::Prism,
        ];

        for &a2 in &Shape2D::ALL {
            for &b2 in &Shape2D::ALL {
                if a2 == b2 {
                    continue;
                }
                let c2 = Shape2D::ALL
                    .into_iter()
                    .find(|&x| x != a2 && x != b2)
                    .unwrap();
                for &a3 in &all_3d {
                    for &b3 in &all_3d {
                        let counts = count_symbols(a3, b3);
                        let outcome = solve(a2, b2, a3, b3);
                        if counts.iter().any(|&c| c > 2) {
                            assert!(matches!(outcome, SolveOutcome::InvalidConditions(_)));
                            continue;
                        }

                        let mut missing = Vec::new();
                        for s in Shape2D::ALL {
                            for _ in 0..(2 - counts[s as usize]) {
                                missing.push(s);
                            }
                        }
                        let mut state = [
                            a3.components(),
                            b3.components(),
                            sorted_pair(missing[0], missing[1]),
                        ];
                        let target = [
                            a2.target_dissection(),
                            b2.target_dissection(),
                            c2.target_dissection(),
                        ];

                        match outcome {
                            SolveOutcome::AlreadySolved => assert_eq!(state, target),
                            SolveOutcome::Solved(steps) => {
                                assert!(!steps.is_empty() && steps.len() <= 3);
                                for step in steps {
                                    state = apply_swap(state, step).unwrap();
                                }
                                assert_eq!(state, target);
                            }
                            SolveOutcome::InvalidConditions(msg) => {
                                panic!("Unexpected failure for ({a2:?}, {b2:?}, {a3:?}, {b3:?}): {msg}");
                            }
                        }
                    }
                }
            }
        }
    }
}
