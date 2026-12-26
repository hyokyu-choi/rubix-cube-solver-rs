use crate::core::{CubeMove, CubeState};

impl CubeState {
    pub fn get_solution(&mut self) -> Vec<CubeMove> {
        let mut solution: Vec<CubeMove> = Vec::new();

        todo!();

        solution
    }
    pub fn get_solution_string(&mut self) -> String {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::CubeInterface;

    #[test]
    fn test_solve_returns_valid_solution() {
        let init = CubeState::new();
        let mut state = CubeState::scramble();
        let solution = state.get_solution();
        state.apply_moves(&solution);
        assert_eq!(state, init, "scramble is not solved!");
    }
}
