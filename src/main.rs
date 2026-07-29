use std::{collections::VecDeque, fmt::Display};

/// Sudoku cell
/// -1 = empty (0 = invalid)
/// -N = bitset of possibilities N = 1111111BBBBBBBBB, B=1 indicates this number can be present
/// +N = solved cell with value N
#[derive(Clone, Copy, PartialEq, Eq)]
struct Cell(i16);

impl Cell {
    pub fn empty() -> Self {
        Cell(-1)
    }
    pub fn solved(value: i16) -> Self {
        Cell(value)
    }
    pub fn is_solved(&self) -> bool {
        self.0 > 0
    }
    pub fn can_be(&self, value: i16) -> bool {
        self.0 < 0 && (self.0 & (1 << (value - 1))) != 0
    }
    pub fn remove_possibility(&mut self, value: i16) {
        debug_assert!(value >= 1 && value <= 9);
        if self.0 < 0 {
            self.0 &= !(1 << (value - 1));
        }
    }
    pub fn add_possibility(&mut self, value: i16) {
        debug_assert!(value >= 1 && value <= 9);
        if self.0 < 0 {
            self.0 |= 1 << (value - 1);
        }
    }
    pub fn all_possibilities(&self) -> impl Iterator<Item = i16> + '_ {
        (1..=9).filter(move |&v| self.can_be(v))
    }
    pub fn count_possibilities(&self) -> u32 {
        if self.0 < 0 {
            self.0.count_ones() - 7
        } else {
            0
        }
    }
    // If this cell has only one possibility, extract it as an integer
    pub fn extract_solution(&self) -> Option<u32> {
        if self.count_possibilities() == 1 {
            Some((self.0 & 0x1FF).ilog2() + 1)
        } else {
            None
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
enum RuleSet {
    Standard,
    Diagonals
}

#[derive(Clone)]
struct Board {
    cells: [[Cell; 9]; 9],
}

impl Board {
    fn parse(s: &str) -> Self {
        let mut cells = [[Cell::empty(); 9]; 9];
        for (r, l) in s.lines().enumerate() {
            for (c, ch) in l.trim().chars().enumerate() {
                if let Some(d) = ch.to_digit(10) {
                    if d > 0 {
                        cells[r][c] = Cell::solved(d as i16);
                    }
                }
            }   
        }
        Board { cells }
    }
}

impl Display for Board {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in &self.cells {
            for cell in row {
                if cell.is_solved() {
                    write!(f, "{} ", cell.0)?;
                } else {
                    write!(f, "(")?;
                    for p in cell.all_possibilities() {
                        write!(f, "{}", p)?;
                    }
                    write!(f, ")")?;
                    //write!(f, ". ")?;
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

impl Board {
    fn is_valid(&self, rs: &RuleSet) -> bool {
        for row in 0..9 {
            let mut not_seen = Cell::empty();
            for col in 0..9 {
                let cell = self.cells[row][col];
                if cell.is_solved() {
                    if not_seen.can_be(cell.0) {
                        not_seen.remove_possibility(cell.0);
                    } else {
                        return false;
                    }
                } else {
                    // also check if we have non-solved cells with zero possibilities
                    // which implies an error
                    if cell.count_possibilities() == 0 {
                        return false;
                    }
                }
            }
        }
        for col in 0..9 {
            let mut not_seen = Cell::empty();
            for row in 0..9 {
                let cell = self.cells[row][col];
                if cell.is_solved() {
                    if not_seen.can_be(cell.0) {
                        not_seen.remove_possibility(cell.0);
                    } else {
                        return false;
                    }
                }
            }
        }
        // Check 3x3 boxes
        for box_row in 0..3 {
            for box_col in 0..3 {
                let mut not_seen = Cell::empty();
                for r in 0..3 {
                    for c in 0..3 {
                        let cell = self.cells[box_row * 3 + r][box_col * 3 + c];
                        if cell.is_solved() {
                            if not_seen.can_be(cell.0) {
                                not_seen.remove_possibility(cell.0);
                            } else {
                                return false;
                            }   
                        }
                    }
                }
            }
        }
        if rs == &RuleSet::Diagonals {
            // TL-BR diagonal
            let mut not_seen = Cell::empty();
            for i in 0..9 {
                let cell = self.cells[i][i];
                if cell.is_solved() {
                    if not_seen.can_be(cell.0) {
                        not_seen.remove_possibility(cell.0);
                    } else {    
                        return false;
                    }
                }
            }
            // TR-BL diagonal
            let mut not_seen = Cell::empty();
            for i in 0..9 {
                let cell = self.cells[i][8 - i];
                if cell.is_solved() {
                    if not_seen.can_be(cell.0) {
                        not_seen.remove_possibility(cell.0);
                    } else {
                        return false;
                    }
                }
            }
        }
        true
    }

    /// Restrict the possible numbers in a cell
    /// Returns true if the cell was fully solved
    fn restrict_possibilities_for_cell(&mut self, r: usize, c: usize, rs: &RuleSet) -> bool {
        let mut cell = self.cells[r][c];
        // go over row
        for i in 0..9 {
            let other_cell = self.cells[r][i];
            if other_cell.is_solved() {
                cell.remove_possibility(other_cell.0);
            }
        }
        // go over column
        for i in 0..9 {
            let other_cell = self.cells[i][c];
            if other_cell.is_solved() {
                cell.remove_possibility(other_cell.0);
            }
        }
        // go over box
        let box_row = r / 3;
        let box_col = c / 3;
        for i in 0..3 {
            for j in 0..3 {
                let other_cell = self.cells[box_row * 3 + i][box_col * 3 + j];
                if other_cell.is_solved() {
                    cell.remove_possibility(other_cell.0);
                }
            }
        }
        if rs == &RuleSet::Diagonals {
            // check diagonals if applicable
            if r == c { // on the TL-BR diagonal
                for i in 0..9 {
                    let other_cell = self.cells[i][i];
                    if other_cell.is_solved() {
                        cell.remove_possibility(other_cell.0);
                    }
                }
            }
            if r + c == 8 { // on the TR-BL diagonal
                for i in 0..9 {
                    let other_cell = self.cells[i][8 - i];
                    if other_cell.is_solved() {
                        cell.remove_possibility(other_cell.0);
                    }
                }
            }
        }
        match cell.extract_solution() {
            Some(value) => {
                self.cells[r][c] = Cell::solved(value as i16);
                true
            }
            None => {
                self.cells[r][c] = cell;
                false
            },
        }
    }

    fn solve_simple(&mut self, rs: &RuleSet) {
        loop {
            let mut any_cell_solved = false;
            for i in 0..9 {
                for j in 0..9 {
                    if self.cells[i][j].is_solved() {
                        continue;
                    }
                    any_cell_solved |= self.restrict_possibilities_for_cell(i, j, rs);
                }
            }
            if !any_cell_solved {
                break;
            }
        }
    }

    fn is_solved(&self) -> bool {
        for row in 0..9 {
            for col in 0..9 {
                if !self.cells[row][col].is_solved() {
                    return false;
                }
            }
        }
        true
    }
}

struct SudokuSolver {
    queue: VecDeque<Board>,
    solutions: Vec<Board>,
    find_all: bool,
    rule_set: RuleSet,
}

impl SudokuSolver {
    pub fn new(initial_board: Board, find_all: bool, rule_set: RuleSet) -> Self {
        let mut queue = VecDeque::new();
        queue.push_back(initial_board);
        SudokuSolver {
            queue,
            solutions: Vec::new(),
            find_all,
            rule_set,
        }
    }

    pub fn solve(&mut self) {
        while !self.queue.is_empty() {
            let mut b = self.queue.pop_front().unwrap();
            // solve the board deterministically
            b.solve_simple(&self.rule_set);
            if !b.is_valid(&self.rule_set) {
                //println!("Discarding invalid board:\n{}", b);
                // invalid board, discard
                continue;
            } else if b.is_solved() {
                //println!("Found solution:\n{}", b);
                // success
                self.solutions.push(b);
                if self.find_all { continue }
                else { break }
            } else {
                // board couldn't be completely solved deterministically
                // fork the board by choosing a cell and cloning
                // it for each possibility
                // choose a cell with the least possibilities
                let (mut min, mut min_r, mut min_c) = (10, 0, 0);
                for r in 0..9 {
                    for c in 0..9 {
                        let cell = b.cells[r][c];
                        if !cell.is_solved() {
                            let count = cell.count_possibilities();
                            if count < min {
                                (min, min_r, min_c) = (count, r, c);
                            }
                        }
                    }
                }
                // fork at (min_r, min_c)
                for p in b.cells[min_r][min_c].all_possibilities() {
                    let mut new_board = b.clone();
                    new_board.cells[min_r][min_c] = Cell::solved(p as i16);
                    //println!("Forking at ({}, {}) with possibility {}:\n{}", min_r, min_c, p, new_board);
                    self.queue.push_back(new_board);
                }
            }
        }
    }
}

fn main() {
    let b = Board::parse(
       "8........
        ..36.....
        .7..9.2..
        .5...7...
        ....457..
        ...1...3.
        ..1....68
        ..85...1.
        .9....4.."
    );
    println!("{}", b);

    let mut ss = SudokuSolver::new(b, true, RuleSet::Standard);
    ss.solve();
    for sol in ss.solutions {
        println!("{}", sol);
    }
}
