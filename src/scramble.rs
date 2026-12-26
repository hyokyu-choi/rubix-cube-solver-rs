use crate::core::{CubeOperator, CubeState};
use rand::{RngExt, seq::SliceRandom};

impl CubeState {
    pub fn scramble() -> Self {
        let mut c_orientation: [u8; 8] = [0; 8];
        let mut c_permutation: [u8; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
        let mut e_orientation: [u8; 12] = [0; 12];
        let mut e_permutation: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];

        let mut rng = rand::rng();

        for x in &mut c_orientation[..7] {
            *x = rng.random_range(0..3);
        }
        for x in &mut e_orientation[..11] {
            *x = rng.random_range(0..2);
        }
        c_permutation.shuffle(&mut rng);
        e_permutation.shuffle(&mut rng);
        let c_sum: u8 = c_orientation[..7].iter().sum();
        c_orientation[7] = 3 - (c_sum % 3);
        let e_sum: u8 = e_orientation[..11].iter().sum();
        e_orientation[11] = e_sum % 2;

        let c_parity = Self::calculate_parity(&c_permutation);
        let e_parity = Self::calculate_parity(&e_permutation);

        if c_parity != e_parity {
            let temp = c_permutation[0];
            c_permutation[0] = c_permutation[1];
            c_permutation[1] = temp;
        }

        Self::set_state(c_orientation, c_permutation, e_orientation, e_permutation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_scramble_invalid_corner_orientation() {
        let init = CubeState::new();
        let scramble = CubeState::scramble();
        assert!(scramble != init, "cube is not scrambled!");
        assert!(
            scramble.is_valid_corner_orientation(),
            "corner orientation of scramble is invalid!"
        );
    }

    #[test]
    fn detect_scramble_invalid_edge_orientation() {
        let init = CubeState::new();
        let scramble = CubeState::scramble();
        assert!(scramble != init, "cube is not scrambled!");
        assert!(
            scramble.is_valid_edge_orientation(),
            "edge orientation of scramble is invalid!"
        );
    }

    #[test]
    fn detect_scramble_invalid_permutation() {
        let init = CubeState::new();
        let scramble = CubeState::scramble();
        assert!(scramble != init, "cube is not scrambled!");
        assert!(
            scramble.is_valid_permutation(),
            "permutation parity of scramble is invalid!"
        );
    }
}
