use std::fmt;

pub trait CubeOperator {
    fn r(&mut self) -> &mut Self;
    fn l(&mut self) -> &mut Self;
    fn u(&mut self) -> &mut Self;
    fn d(&mut self) -> &mut Self;
    fn f(&mut self) -> &mut Self;
    fn b(&mut self) -> &mut Self;

    fn calculate_parity(permutation: &[u8]) -> u8;
    fn get_edge_parity(&self) -> u8;
    fn get_corner_parity(&self) -> u8;

    fn is_valid_edge_orientation(&self) -> bool;
    fn is_valid_corner_orientation(&self) -> bool;
    fn is_valid_permutation(&self) -> bool;

    fn is_valid_state(&self) -> bool {
        self.is_valid_edge_orientation()
            && self.is_valid_corner_orientation()
            && self.is_valid_permutation()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CubeMove {
    U,
    U2,
    UPrime,
    D,
    D2,
    DPrime,
    R,
    R2,
    RPrime,
    L,
    L2,
    LPrime,
    F,
    F2,
    FPrime,
    B,
    B2,
    BPrime,
}

pub trait CubeInterface: CubeOperator {
    fn apply_move(&mut self, mv: CubeMove) -> &mut Self;
    fn apply_moves(&mut self, moves: &[CubeMove]) -> &mut Self {
        for &mv in moves {
            self.apply_move(mv);
        }
        self
    }
    fn apply_move_string(&mut self, rot_str: &str) -> Result<&mut Self, String> {
        let moves = convert_str_to_moves(rot_str)?;
        self.apply_moves(&moves);
        Ok(self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CubeState {
    c_orientation: [u8; 8],
    c_permutation: [u8; 8],
    e_orientation: [u8; 12],
    e_permutation: [u8; 12],
}

impl CubeState {
    pub fn new() -> Self {
        Self {
            c_orientation: [0; 8],
            c_permutation: [0, 1, 2, 3, 4, 5, 6, 7],
            e_orientation: [0; 12],
            e_permutation: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        }
    }

    pub fn set_state(
        c_orientation: [u8; 8],
        c_permutation: [u8; 8],
        e_orientation: [u8; 12],
        e_permutation: [u8; 12],
    ) -> Self {
        Self {
            c_orientation,
            c_permutation,
            e_orientation,
            e_permutation,
        }
    }
}

impl fmt::Display for CubeState {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "cube state:\n\t{:?}\n\t{:?}\n\t{:?}\n\t{:?}",
            self.c_orientation, self.c_permutation, self.e_orientation, self.e_permutation
        )
    }
}

impl CubeOperator for CubeState {
    fn r(&mut self) -> &mut Self {
        let cp = self.c_permutation;
        let co = self.c_orientation;
        let ep = self.e_permutation;
        let eo = self.e_orientation;

        self.c_permutation = [cp[4], cp[1], cp[2], cp[0], cp[7], cp[5], cp[6], cp[3]];
        self.c_orientation = [
            (co[4] + 2) % 3,
            co[1],
            co[2],
            (co[0] + 1) % 3,
            (co[7] + 1) % 3,
            co[5],
            co[6],
            (co[3] + 2) % 3,
        ];
        self.e_permutation = [
            ep[8], ep[1], ep[2], ep[3], ep[11], ep[5], ep[6], ep[7], ep[4], ep[9], ep[10], ep[0],
        ];
        self.e_orientation = [
            eo[8], eo[1], eo[2], eo[3], eo[11], eo[5], eo[6], eo[7], eo[4], eo[9], eo[10], eo[0],
        ];

        self
    }
    fn l(&mut self) -> &mut Self {
        let cp = self.c_permutation;
        let co = self.c_orientation;
        let ep = self.e_permutation;
        let eo = self.e_orientation;

        self.c_permutation = [cp[0], cp[2], cp[6], cp[3], cp[4], cp[1], cp[5], cp[7]];
        self.c_orientation = [
            co[0],
            (co[2] + 1) % 3,
            (co[6] + 2) % 3,
            co[3],
            co[4],
            (co[1] + 2) % 3,
            (co[5] + 1) % 3,
            co[7],
        ];
        self.e_permutation = [
            ep[0], ep[1], ep[10], ep[3], ep[4], ep[5], ep[9], ep[7], ep[8], ep[2], ep[6], ep[11],
        ];
        self.e_orientation = [
            eo[0], eo[1], eo[10], eo[3], eo[4], eo[5], eo[9], eo[7], eo[8], eo[2], eo[6], eo[11],
        ];

        self
    }
    fn u(&mut self) -> &mut Self {
        let cp = self.c_permutation;
        let co = self.c_orientation;
        let ep = self.e_permutation;
        let eo = self.e_orientation;

        self.c_permutation = [cp[3], cp[0], cp[1], cp[2], cp[4], cp[5], cp[6], cp[7]];
        self.c_orientation = [co[3], co[0], co[1], co[2], co[4], co[5], co[6], co[7]];
        self.e_permutation = [
            ep[3], ep[0], ep[1], ep[2], ep[4], ep[5], ep[6], ep[7], ep[8], ep[9], ep[10], ep[11],
        ];
        self.e_orientation = [
            eo[3], eo[0], eo[1], eo[2], eo[4], eo[5], eo[6], eo[7], eo[8], eo[9], eo[10], eo[11],
        ];

        self
    }
    fn d(&mut self) -> &mut Self {
        let cp = self.c_permutation;
        let co = self.c_orientation;
        let ep = self.e_permutation;
        let eo = self.e_orientation;

        self.c_permutation = [cp[0], cp[1], cp[2], cp[3], cp[5], cp[6], cp[7], cp[4]];
        self.c_orientation = [co[0], co[1], co[2], co[3], co[5], co[6], co[7], co[4]];
        self.e_permutation = [
            ep[0], ep[1], ep[2], ep[3], ep[5], ep[6], ep[7], ep[4], ep[8], ep[9], ep[10], ep[11],
        ];
        self.e_orientation = [
            eo[0], eo[1], eo[2], eo[3], eo[5], eo[6], eo[7], eo[4], eo[8], eo[9], eo[10], eo[11],
        ];

        self
    }
    fn f(&mut self) -> &mut Self {
        let cp = self.c_permutation;
        let co = self.c_orientation;
        let ep = self.e_permutation;
        let eo = self.e_orientation;

        self.c_permutation = [cp[1], cp[5], cp[2], cp[3], cp[0], cp[4], cp[6], cp[7]];
        self.c_orientation = [
            (co[1] + 1) % 3,
            (co[5] + 2) % 3,
            co[2],
            co[3],
            (co[0] + 2) % 3,
            (co[4] + 1) % 3,
            co[6],
            co[7],
        ];
        self.e_permutation = [
            ep[0], ep[9], ep[2], ep[3], ep[4], ep[8], ep[6], ep[7], ep[1], ep[5], ep[10], ep[11],
        ];
        self.e_orientation = [
            eo[0],
            1 - eo[9],
            eo[2],
            eo[3],
            eo[4],
            1 - eo[8],
            eo[6],
            eo[7],
            1 - eo[1],
            1 - eo[5],
            eo[10],
            eo[11],
        ];

        self
    }
    fn b(&mut self) -> &mut Self {
        let cp = self.c_permutation;
        let co = self.c_orientation;
        let ep = self.e_permutation;
        let eo = self.e_orientation;

        self.c_permutation = [cp[0], cp[1], cp[3], cp[7], cp[4], cp[5], cp[2], cp[6]];
        self.c_orientation = [
            co[0],
            co[1],
            (co[3] + 1) % 3,
            (co[7] + 2) % 3,
            co[4],
            co[5],
            (co[2] + 2) % 3,
            (co[6] + 1) % 3,
        ];
        self.e_permutation = [
            ep[0], ep[1], ep[2], ep[11], ep[4], ep[5], ep[6], ep[10], ep[8], ep[9], ep[3], ep[7],
        ];
        self.e_orientation = [
            eo[0],
            eo[1],
            eo[2],
            1 - eo[11],
            eo[4],
            eo[5],
            eo[6],
            1 - eo[10],
            eo[8],
            eo[9],
            1 - eo[3],
            1 - eo[7],
        ];

        self
    }

    fn calculate_parity(permutation: &[u8]) -> u8 {
        let n = permutation.len();
        let mut visited = vec![false; n];
        let mut swap_count = 0;

        for i in 0..n {
            if visited[i] {
                continue;
            }

            let mut cycle_size = 0;
            let mut current = i;

            while !visited[current] {
                visited[current] = true;
                current = permutation[current] as usize;
                cycle_size += 1;
            }

            if cycle_size > 1 {
                swap_count += cycle_size - 1;
            }
        }

        swap_count % 2
    }
    fn get_edge_parity(&self) -> u8 {
        Self::calculate_parity(&self.e_permutation)
    }
    fn get_corner_parity(&self) -> u8 {
        Self::calculate_parity(&self.c_permutation)
    }

    fn is_valid_edge_orientation(&self) -> bool {
        self.e_orientation.iter().sum::<u8>() % 2 == 0
    }
    fn is_valid_corner_orientation(&self) -> bool {
        self.c_orientation.iter().sum::<u8>() % 3 == 0
    }
    fn is_valid_permutation(&self) -> bool {
        let c_parity = self.get_corner_parity();
        let e_parity = self.get_edge_parity();

        c_parity == e_parity
    }
}

impl CubeInterface for CubeState {
    fn apply_move(&mut self, mv: CubeMove) -> &mut Self {
        match mv {
            CubeMove::U => self.u(),
            CubeMove::U2 => self.u().u(),
            CubeMove::UPrime => self.u().u().u(),
            CubeMove::D => self.d(),
            CubeMove::D2 => self.d().d(),
            CubeMove::DPrime => self.d().d().d(),
            CubeMove::R => self.r(),
            CubeMove::R2 => self.r().r(),
            CubeMove::RPrime => self.r().r().r(),
            CubeMove::L => self.l(),
            CubeMove::L2 => self.l().l(),
            CubeMove::LPrime => self.l().l().l(),
            CubeMove::F => self.f(),
            CubeMove::F2 => self.f().f(),
            CubeMove::FPrime => self.f().f().f(),
            CubeMove::B => self.b(),
            CubeMove::B2 => self.b().b(),
            CubeMove::BPrime => self.b().b().b(),
        }
    }
}

fn convert_char_to_move(move_char: char, suffix: Option<char>) -> Result<CubeMove, String> {
    match (move_char, suffix) {
        ('U', None) => Ok(CubeMove::U),
        ('D', None) => Ok(CubeMove::D),
        ('R', None) => Ok(CubeMove::R),
        ('L', None) => Ok(CubeMove::L),
        ('F', None) => Ok(CubeMove::F),
        ('B', None) => Ok(CubeMove::B),
        ('U', Some('2')) => Ok(CubeMove::U2),
        ('D', Some('2')) => Ok(CubeMove::D2),
        ('R', Some('2')) => Ok(CubeMove::R2),
        ('L', Some('2')) => Ok(CubeMove::L2),
        ('F', Some('2')) => Ok(CubeMove::F2),
        ('B', Some('2')) => Ok(CubeMove::B2),
        ('U', Some('\'')) => Ok(CubeMove::UPrime),
        ('D', Some('\'')) => Ok(CubeMove::DPrime),
        ('R', Some('\'')) => Ok(CubeMove::RPrime),
        ('L', Some('\'')) => Ok(CubeMove::LPrime),
        ('F', Some('\'')) => Ok(CubeMove::FPrime),
        ('B', Some('\'')) => Ok(CubeMove::BPrime),
        (_, Some(suf_char)) => Err(format!(
            "Invalid cube move string format: {}{}",
            move_char, suf_char
        )),
        (_, _) => Err(format!("Invalid cube move string format: {}", move_char)),
    }
}

fn convert_str_to_moves(move_str: &str) -> Result<Vec<CubeMove>, String> {
    let cube_moves = "UDRLFB";
    let mut moves = Vec::new();
    let mut moves_char = move_str.chars().peekable();

    while let Some(move_char) = moves_char.next() {
        if move_char == ' ' {
            continue;
        } else if !cube_moves.contains(move_char) {
            return Err(format!("Invalid cube moves string format: {}", move_str));
        }
        let suffix = moves_char.next_if(|&next_c| next_c == '2' || next_c == '\'');

        moves.push(convert_char_to_move(move_char, suffix)?);
    }
    Ok(moves)
}

fn reverse_moves(moves: &[CubeMove]) -> Vec<CubeMove> {
    moves.iter().rev().copied().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn init() -> CubeState {
        CubeState::new()
    }

    // ── 초기 상태 ─────────────────────────────────────────────────────────────

    #[test]
    fn new_has_identity_permutations() {
        let cube = init();
        assert_eq!(cube.c_permutation, [0, 1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(cube.e_permutation, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
    }

    #[test]
    fn new_has_zero_orientations() {
        let cube = init();
        assert_eq!(cube.c_orientation, [0; 8]);
        assert_eq!(cube.e_orientation, [0; 12]);
    }

    #[test]
    fn new_is_valid() {
        assert!(init().is_valid_state());
    }

    #[test]
    fn new_has_even_parity() {
        let cube = init();
        assert_eq!(cube.get_corner_parity(), 0);
        assert_eq!(cube.get_edge_parity(), 0);
    }

    // ── 유효성 보존: 각 회전 후에도 valid_state() = true ─────────────────────

    #[test]
    fn r_preserves_validity() {
        assert!(init().r().is_valid_state());
    }

    #[test]
    fn l_preserves_validity() {
        assert!(init().l().is_valid_state());
    }

    #[test]
    fn u_preserves_validity() {
        assert!(init().u().is_valid_state());
    }

    #[test]
    fn d_preserves_validity() {
        assert!(init().d().is_valid_state());
    }

    #[test]
    fn f_preserves_validity() {
        assert!(init().f().is_valid_state());
    }

    #[test]
    fn b_preserves_validity() {
        assert!(init().b().is_valid_state());
    }

    // ── 단면 회전 후 정확한 순열 / 방향 값 ──────────────────────────────────

    #[test]
    fn r_corner_permutation() {
        // R: 코너 4사이클 (0←4←7←3←0)
        // solved에서: new = [cp[4], 1, 2, cp[0], cp[7], 5, 6, cp[3]] = [4,1,2,0,7,5,6,3]
        let cube = {
            let mut c = init();
            c.r();
            c
        };
        assert_eq!(cube.c_permutation, [4, 1, 2, 0, 7, 5, 6, 3]);
    }

    #[test]
    fn r_corner_orientation() {
        // R: 코너 0,4는 +2, 코너 3,7은 +1 (solved → all 0 이므로 그대로)
        let cube = {
            let mut c = init();
            c.r();
            c
        };
        assert_eq!(cube.c_orientation, [2, 0, 0, 1, 1, 0, 0, 2]);
    }

    #[test]
    fn r_edge_permutation() {
        // R: 엣지 4사이클 (0←8←4←11←0)
        // solved에서: [8,1,2,3,11,5,6,7,4,9,10,0]
        let cube = {
            let mut c = init();
            c.r();
            c
        };
        assert_eq!(cube.e_permutation, [8, 1, 2, 3, 11, 5, 6, 7, 4, 9, 10, 0]);
    }

    #[test]
    fn r_does_not_flip_edge_orientation() {
        // R/L 회전은 엣지 방향을 바꾸지 않는다
        let cube = {
            let mut c = init();
            c.r();
            c
        };
        assert_eq!(cube.e_orientation, [0; 12]);
    }

    #[test]
    fn l_corner_permutation() {
        // L: 코너 4사이클 (1←2←6←5←1)
        // solved에서: [0,2,6,3,4,1,5,7]
        let cube = {
            let mut c = init();
            c.l();
            c
        };
        assert_eq!(cube.c_permutation, [0, 2, 6, 3, 4, 1, 5, 7]);
    }

    #[test]
    fn l_corner_orientation() {
        // L: 코너 1,5는 +1, 코너 2,6은 +2
        let cube = {
            let mut c = init();
            c.l();
            c
        };
        assert_eq!(cube.c_orientation, [0, 1, 2, 0, 0, 2, 1, 0]);
    }

    #[test]
    fn l_edge_permutation() {
        // L: 엣지 4사이클 (2←10←6←9←2)
        // solved에서: [0,1,10,3,4,5,9,7,8,2,6,11]
        let cube = {
            let mut c = init();
            c.l();
            c
        };
        assert_eq!(cube.e_permutation, [0, 1, 10, 3, 4, 5, 9, 7, 8, 2, 6, 11]);
    }

    #[test]
    fn u_corner_permutation() {
        // U: 코너 4사이클 (0←3←2←1←0)
        // solved에서: [3,0,1,2,4,5,6,7]
        let cube = {
            let mut c = init();
            c.u();
            c
        };
        assert_eq!(cube.c_permutation, [3, 0, 1, 2, 4, 5, 6, 7]);
    }

    #[test]
    fn u_does_not_change_orientations() {
        // U/D 회전은 방향을 바꾸지 않는다
        let cube = {
            let mut c = init();
            c.u();
            c
        };
        assert_eq!(cube.c_orientation, [0; 8]);
        assert_eq!(cube.e_orientation, [0; 12]);
    }

    #[test]
    fn u_edge_permutation() {
        // U: 엣지 4사이클 (0←3←2←1←0)
        // solved에서: [3,0,1,2,4,5,6,7,8,9,10,11]
        let cube = {
            let mut c = init();
            c.u();
            c
        };
        assert_eq!(cube.e_permutation, [3, 0, 1, 2, 4, 5, 6, 7, 8, 9, 10, 11]);
    }

    #[test]
    fn d_corner_permutation() {
        // D: 코너 4사이클 (4←5←6←7←4)
        // solved에서: [0,1,2,3,5,6,7,4]
        let cube = {
            let mut c = init();
            c.d();
            c
        };
        assert_eq!(cube.c_permutation, [0, 1, 2, 3, 5, 6, 7, 4]);
    }

    #[test]
    fn d_edge_permutation() {
        // D: 엣지 4사이클 (4←5←6←7←4)
        // solved에서: [0,1,2,3,5,6,7,4,8,9,10,11]
        let cube = {
            let mut c = init();
            c.d();
            c
        };
        assert_eq!(cube.e_permutation, [0, 1, 2, 3, 5, 6, 7, 4, 8, 9, 10, 11]);
    }

    #[test]
    fn f_corner_permutation() {
        // F: 코너 4사이클 (0←1←5←4←0)
        // solved에서: [1,5,2,3,0,4,6,7]
        let cube = {
            let mut c = init();
            c.f();
            c
        };
        assert_eq!(cube.c_permutation, [1, 5, 2, 3, 0, 4, 6, 7]);
    }

    #[test]
    fn f_corner_orientation() {
        // F: 코너 0,4는 +2, 코너 1,5는 +1
        let cube = {
            let mut c = init();
            c.f();
            c
        };
        assert_eq!(cube.c_orientation, [1, 2, 0, 0, 2, 1, 0, 0]);
    }

    #[test]
    fn f_edge_permutation() {
        // F: 엣지 4사이클 (1←9←5←8←1)
        // solved에서: [0,9,2,3,4,8,6,7,1,5,10,11]
        let cube = {
            let mut c = init();
            c.f();
            c
        };
        assert_eq!(cube.e_permutation, [0, 9, 2, 3, 4, 8, 6, 7, 1, 5, 10, 11]);
    }

    #[test]
    fn f_flips_edge_orientations() {
        // F/B 회전은 인접 엣지의 방향을 반전시킨다
        // F: 엣지 1,5,8,9 반전 → solved에서 모두 1이 됨
        let cube = {
            let mut c = init();
            c.f();
            c
        };
        assert_eq!(cube.e_orientation, [0, 1, 0, 0, 0, 1, 0, 0, 1, 1, 0, 0]);
    }

    #[test]
    fn b_corner_permutation() {
        // B: 코너 4사이클 (2←3←7←6←2)
        // solved에서: [0,1,3,7,4,5,2,6]
        let cube = {
            let mut c = init();
            c.b();
            c
        };
        assert_eq!(cube.c_permutation, [0, 1, 3, 7, 4, 5, 2, 6]);
    }

    #[test]
    fn b_corner_orientation() {
        // B: 코너 2,6은 +1, 코너 3,7은 +2
        let cube = {
            let mut c = init();
            c.b();
            c
        };
        assert_eq!(cube.c_orientation, [0, 0, 1, 2, 0, 0, 2, 1]);
    }

    #[test]
    fn b_edge_permutation_cycle() {
        let cube = {
            let mut c = init();
            c.b();
            c
        };
        assert_eq!(
            cube.e_permutation[3], 11,
            "B: pos 3 should receive edge from pos 11"
        );
        assert_eq!(
            cube.e_permutation[7], 10,
            "B: pos 7 should receive edge from pos 10"
        );
        assert_eq!(
            cube.e_permutation[10], 3,
            "B: pos 10 should receive edge from pos 3 (BUG: got ep[0] instead of ep[3])"
        );
        assert_eq!(
            cube.e_permutation[11], 7,
            "B: pos 11 should receive edge from pos 7"
        );
        // 영향받지 않는 엣지
        assert_eq!(cube.e_permutation[0], 0);
        assert_eq!(cube.e_permutation[1], 1);
    }

    // ── X^4 = I : 4회 반복은 항등원 ────────────────────────────────────────

    #[test]
    fn r4_is_identity() {
        let mut cube = init();
        cube.r().r().r().r();
        assert_eq!(cube, init());
    }

    #[test]
    fn l4_is_identity() {
        let mut cube = init();
        cube.l().l().l().l();
        assert_eq!(cube, init());
    }

    #[test]
    fn u4_is_identity() {
        let mut cube = init();
        cube.u().u().u().u();
        assert_eq!(cube, init());
    }

    #[test]
    fn d4_is_identity() {
        let mut cube = init();
        cube.d().d().d().d();
        assert_eq!(cube, init());
    }

    #[test]
    fn f4_is_identity() {
        let mut cube = init();
        cube.f().f().f().f();
        assert_eq!(cube, init());
    }

    /// B^4 = I 여야 한다.
    ///
    /// `b()` 메서드의 e_permutation 인덱스 10에 버그가 있어 이 테스트는
    /// 현재 **실패**한다. 버그 수정 후 통과해야 한다.
    #[test]
    fn b4_is_identity() {
        let mut cube = init();
        cube.b().b().b().b();
        assert_eq!(cube, init());
    }

    // ── X · X' = I : 역회전 = X^3 ──────────────────────────────────────────

    #[test]
    fn r_then_r_prime_is_identity() {
        // R' = R^3이므로 R·R' = R^4 = I
        // 중간 상태(U²)에서 시작해 R, R'을 적용해도 동일 상태로 복귀해야 한다
        let before = {
            let mut c = init();
            c.u().u();
            c
        };
        let after = {
            let mut c = init();
            c.u().u().r().r().r().r();
            c
        };
        assert_eq!(before, after);
    }

    #[test]
    fn f_then_f_prime_is_identity() {
        let before = {
            let mut c = init();
            c.r().u();
            c
        };
        let after = {
            let mut c = init();
            c.r().u().f().f().f().f();
            c
        };
        assert_eq!(before, after);
    }

    // ── 패리티 ──────────────────────────────────────────────────────────────

    #[test]
    fn single_quarter_turn_has_odd_parity() {
        // 단면 90° 회전은 4사이클(= 3 트랜스포지션) → 홀수 패리티
        // 코너와 엣지 패리티가 같아야(둘 다 1) valid_permutation()이 true
        let cube = {
            let mut c = init();
            c.r();
            c
        };
        assert_eq!(cube.get_corner_parity(), 1);
        assert_eq!(cube.get_edge_parity(), 1);
    }

    #[test]
    fn half_turn_has_even_parity() {
        // 180° 회전(R²)은 두 개의 2사이클 = 짝수 패리티
        let cube = {
            let mut c = init();
            c.r().r();
            c
        };
        assert_eq!(cube.get_corner_parity(), 0);
        assert_eq!(cube.get_edge_parity(), 0);
    }

    // ── 잘못된 상태 감지 ────────────────────────────────────────────────────

    #[test]
    fn detects_invalid_corner_orientation() {
        // 코너 방향 합이 3의 배수가 아님 → 무효
        let mut co = [0u8; 8];
        co[0] = 1; // 합 = 1
        let cube = CubeState::set_state(
            co,
            [0, 1, 2, 3, 4, 5, 6, 7],
            [0; 12],
            [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        );
        assert!(!cube.is_valid_corner_orientation());
        assert!(!cube.is_valid_state());
    }

    #[test]
    fn detects_invalid_edge_orientation() {
        // 엣지 방향 합이 홀수 → 무효
        let mut eo = [0u8; 12];
        eo[0] = 1; // 합 = 1
        let cube = CubeState::set_state(
            [0; 8],
            [0, 1, 2, 3, 4, 5, 6, 7],
            eo,
            [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        );
        assert!(!cube.is_valid_edge_orientation());
        assert!(!cube.is_valid_state());
    }

    #[test]
    fn detects_mismatched_parity() {
        // 코너 2개만 교환 → 코너 패리티 홀수, 엣지 패리티 짝수 → 무효
        let cube = CubeState::set_state(
            [0; 8],
            [1, 0, 2, 3, 4, 5, 6, 7], // 코너 0↔1 교환
            [0; 12],
            [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        );
        assert!(!cube.is_valid_permutation());
        assert!(!cube.is_valid_state());
    }

    #[test]
    fn detects_valid_simultaneous_swap() {
        // 코너 2개 + 엣지 2개를 동시에 교환 → 패리티 동등(홀+홀) → 유효
        let cube = CubeState::set_state(
            [0; 8],
            [1, 0, 2, 3, 4, 5, 6, 7], // 코너 0↔1
            [0; 12],
            [1, 0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11], // 엣지 0↔1
        );
        assert!(cube.is_valid_permutation());
        assert!(cube.is_valid_state());
    }

    // ── 복합 수순 ───────────────────────────────────────────────────────────

    #[test]
    fn r2_l2_period_2() {
        // R과 L은 서로 다른 엣지/코너에 영향하므로
        // (R² L²)² = I
        let mut cube = init();
        for _ in 0..2 {
            cube.r().r().l().l();
        }
        assert_eq!(cube, init());
    }

    #[test]
    fn u2_d2_period_2() {
        // 같은 이유로 (U² D²)² = I
        let mut cube = init();
        for _ in 0..2 {
            cube.u().u().d().d();
        }
        assert_eq!(cube, init());
    }

    #[test]
    fn sexy_move_period_6() {
        // (R U R' U')^6 = I   (Sexy move, 주기 6)
        // R' = R^3, U' = U^3
        let mut cube = init();
        for _ in 0..6 {
            cube.r().u().r().r().r().u().u().u();
        }
        assert_eq!(cube, init());
    }

    #[test]
    fn sledgehammer_period_8() {
        // (R' F R F')^6 = I   (Sledgehammer, 주기 6)
        // R' = R^3, F' = F^3
        let mut cube = init();
        for _ in 0..6 {
            cube.r().r().r().f().r().f().f().f();
        }
        assert_eq!(cube, init());
    }

    #[test]
    fn test_str_to_moves_valid() {
        // 1. 기본 18개 회전 기호 전체 매핑 검증 (공백 포함)
        let all_moves_str = "U D R L F B U2 D2 R2 L2 F2 B2 U' D' R' L' F' B'";
        let expected = vec![
            CubeMove::U,
            CubeMove::D,
            CubeMove::R,
            CubeMove::L,
            CubeMove::F,
            CubeMove::B,
            CubeMove::U2,
            CubeMove::D2,
            CubeMove::R2,
            CubeMove::L2,
            CubeMove::F2,
            CubeMove::B2,
            CubeMove::UPrime,
            CubeMove::DPrime,
            CubeMove::RPrime,
            CubeMove::LPrime,
            CubeMove::FPrime,
            CubeMove::BPrime,
        ];
        assert_eq!(convert_str_to_moves(all_moves_str), Ok(expected));

        // 2. 공백 없이 붙어 있는 문자열 및 마지막 원소 수식어 없는 경우 검증
        assert_eq!(
            convert_str_to_moves("R2U'F"),
            Ok(vec![CubeMove::R2, CubeMove::UPrime, CubeMove::F])
        );

        // 3. 앞뒤 및 연속된 다중 공백 처리 검증
        assert_eq!(
            convert_str_to_moves("  R   U'  "),
            Ok(vec![CubeMove::R, CubeMove::UPrime])
        );

        // 4. 빈 문자열 및 공백만 있는 문자열 처리 검증
        assert_eq!(convert_str_to_moves(""), Ok(vec![]));
        assert_eq!(convert_str_to_moves("   "), Ok(vec![]));
    }

    #[test]
    fn test_str_to_moves_invalid() {
        // 1. 허용되지 않은 면 기호 또는 소문자
        assert!(convert_str_to_moves("R X U").is_err());
        assert!(convert_str_to_moves("r U").is_err());

        // 2. 잘못된 수식어 ('3' 등)
        assert!(convert_str_to_moves("R3").is_err());

        // 3. 중복 수식어 ("R2'", "U''")
        assert!(convert_str_to_moves("R2'").is_err());
        assert!(convert_str_to_moves("U''").is_err());

        // 4. 기호와 수식어 사이 공백 ("R 2") 및 수식어로 시작하는 경우
        assert!(convert_str_to_moves("R 2").is_err());
        assert!(convert_str_to_moves("'R").is_err());
        assert!(convert_str_to_moves("2U").is_err());
    }

    #[test]
    fn test_char_to_move_direct() {
        // 헬퍼 함수 단독 호출 및 에러 메시지 포맷 검증
        assert_eq!(convert_char_to_move('R', Some('2')), Ok(CubeMove::R2));
        assert_eq!(
            convert_char_to_move('X', Some('\'')),
            Err(String::from("Invalid cube move string format: X'"))
        );
        assert_eq!(
            convert_char_to_move('R', Some('3')),
            Err(String::from("Invalid cube move string format: R3"))
        );
        assert_eq!(
            convert_char_to_move('X', None),
            Err(String::from("Invalid cube move string format: X"))
        );
    }

    #[test]
    fn apply_cube_move() {
        let mut cube0 = init();
        let mut cube1 = init();
        cube0
            .apply_move(CubeMove::D2)
            .apply_move(CubeMove::LPrime)
            .apply_move(CubeMove::F)
            .apply_move(CubeMove::U)
            .apply_move(CubeMove::R2)
            .apply_move(CubeMove::BPrime);
        cube1.d().d().l().l().l().f().u().r().r().b().b().b();
        assert_eq!(cube0, cube1);
    }

    #[test]
    fn apply_cube_moves() {
        let mut cube0 = init();
        let mut cube1 = init();
        let rot_vec = vec![
            CubeMove::D2,
            CubeMove::LPrime,
            CubeMove::F,
            CubeMove::U,
            CubeMove::R2,
            CubeMove::BPrime,
        ];
        cube0.apply_moves(&rot_vec);
        cube1.d().d().l().l().l().f().u().r().r().b().b().b();
        assert_eq!(cube0, cube1);
    }

    #[test]
    fn apply_rotate_string() -> Result<(), String> {
        let mut cube0 = init();
        let mut cube1 = init();
        let _ = cube0.apply_move_string("D2L'FUR2B'R")?;
        cube1.d().d().l().l().l().f().u().r().r().b().b().b().r();
        assert_eq!(cube0, cube1);
        Ok(())
    }

    // ── 코너 방향 일관성 (U/D 기준축 불변성) ────────────────────────────────

    #[test]
    fn r2_preserves_corner_orientation() {
        let mut cube = init();
        cube.r().r();
        assert_eq!(
            cube.c_orientation, [0; 8],
            "R2 must preserve corner orientation"
        );
    }

    #[test]
    fn l2_preserves_corner_orientation() {
        let mut cube = init();
        cube.l().l();
        assert_eq!(
            cube.c_orientation, [0; 8],
            "L2 must preserve corner orientation"
        );
    }

    #[test]
    fn f2_preserves_corner_orientation() {
        let mut cube = init();
        cube.f().f();
        assert_eq!(
            cube.c_orientation, [0; 8],
            "F2 must preserve corner orientation"
        );
    }

    #[test]
    fn b2_preserves_corner_orientation() {
        let mut cube = init();
        cube.b().b();
        assert_eq!(
            cube.c_orientation, [0; 8],
            "B2 must preserve corner orientation"
        );
    }

    #[test]
    fn ja_perm_preserves_corner_orientation() -> Result<(), String> {
        let mut cube = init();
        cube.apply_move_string("L'U'LFL'U'LULF'L2ULU")?;
        assert_eq!(cube.c_permutation, [0, 2, 1, 3, 4, 5, 6, 7]);
        assert_eq!(
            cube.c_orientation, [0; 8],
            "Ja-perm must preserve corner orientation (L/F sign consistency)"
        );
        assert_eq!(cube.e_orientation, [0; 12]);
        Ok(())
    }

    #[test]
    fn fb_u2_fb_d2_preserves_corner_orientation() -> Result<(), String> {
        let mut cube = init();
        cube.apply_move_string("FB'U2F'BD2")?;
        assert_eq!(
            cube.c_orientation, [0; 8],
            "F B' U2 F' B D2 must preserve corner orientation (F/B sign consistency)"
        );
        assert_eq!(cube.e_orientation, [0; 12]);
        Ok(())
    }

    #[test]
    fn checkerboard_preserves_corner_orientation() -> Result<(), String> {
        let mut cube = init();
        cube.apply_move_string("R2L2F2B2U2D2")?;
        assert_eq!(cube.c_permutation, [0, 1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(
            cube.c_orientation, [0; 8],
            "Checkerboard must preserve corner orientation"
        );
        assert_eq!(cube.e_orientation, [0; 12]);
        Ok(())
    }

    #[test]
    fn superflip_preserves_corners_and_flips_all_edges() -> Result<(), String> {
        let mut cube = init();
        cube.apply_move_string("UR2FBRB2RU2LB2RU'D'R2FR'LB2U2F2")?;
        assert_eq!(cube.c_permutation, [0, 1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(
            cube.c_orientation, [0; 8],
            "Superflip must preserve corner orientation"
        );
        assert_eq!(cube.e_permutation, [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
        assert_eq!(cube.e_orientation, [1; 12]);
        Ok(())
    }
}
