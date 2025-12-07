use color_eyre::eyre::{Result, eyre};
use rand::{Rng, rngs::ThreadRng};

#[derive(Clone, Copy)]
pub struct Coordinate {
    x: usize,
    y: usize,
}

impl Coordinate {
    pub fn from_x_y(x: usize, y: usize) -> Self {
        Self { x, y }
    }

    pub fn from_idx(idx: usize, board: &Board) -> Self {
        Self {
            x: idx % board.width,
            y: idx / board.width,
        }
    }

    pub fn offset(&self, x: isize, y: isize, board: &Board) -> Result<Self> {
        let x = isize::try_from(self.x).expect("Integer overflow!") + x;
        let y = isize::try_from(self.y).expect("Integer overflow!") + y;

        let b_w = isize::try_from(board.width).expect("Integer overflow!");
        let b_h = isize::try_from(board.height).expect("Integer overflow!");

        if x < 0 || x >= b_w || y < 0 || y >= b_h {
            return Err(eyre!("Position out of range: ({x}, {y})"));
        }

        Ok(Self {
            x: usize::try_from(x).expect("Always in range!"),
            y: usize::try_from(y).expect("Always in range!"),
        })
    }

    pub fn idx(&self, board: &Board) -> usize {
        self.y * board.width + self.x
    }
}

#[derive(Clone)]
pub struct Board {
    width: usize,
    height: usize,
    cells: Vec<usize>,
    // TODO: store rng seed to exactly replay old games / prepared challenges
    rng: ThreadRng,
}

impl Default for Board {
    fn default() -> Self {
        Self::new(4, 4)
    }
}

impl Board {
    pub fn new(width: usize, height: usize) -> Self {
        Board {
            width,
            height,
            cells: vec![0; width * height],
            rng: rand::rng(),
        }
    }

    fn try_from_str(s: &str) -> Result<Self> {
        let mut width = None;
        let mut height = 0;
        let mut cells = vec![];

        for line in s.lines() {
            height += 1;

            let mut w = 0;
            for cell in line.split_whitespace() {
                w += 1;
                cells.push(cell.parse()?);
            }

            match (width, w) {
                (Some(l), r) if l != r => return Err(eyre!("BLA")),
                _ => width = Some(w),
            }
        }

        Ok(Self {
            width: width.unwrap(),
            height,
            cells,
            rng: rand::rng(),
        })
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn cells(&self) -> &[usize] {
        &self.cells
    }

    fn free_cells(&self) -> Vec<Coordinate> {
        self.cells
            .iter()
            .enumerate()
            .filter(|(_, e)| **e == 0)
            .map(|(idx, _)| Coordinate::from_idx(idx, self))
            .collect()
    }

    pub fn has_free_cells(&self) -> bool {
        !self.free_cells().is_empty()
    }

    pub fn add_tile(&mut self) -> Result<()> {
        let free_cells = self.free_cells();

        if free_cells.is_empty() {
            return Err(eyre!("No free cells available!"));
        }

        let random_free_cell_idx = self.rng.random_range(0..free_cells.len());
        let idx = free_cells[random_free_cell_idx].idx(self);
        self.cells[idx] = if self.rng.random_ratio(9, 10) { 2 } else { 4 };

        Ok(())
    }

    pub fn can_move(&self) -> bool {
        // we can always move, if there's at least one free cell
        if !self.free_cells().is_empty() {
            return true;
        }

        // check all cells...
        for y in 0..self.height {
            for x in 0..self.width {
                let this_idx = y * self.width + x;

                // ...if the right neighbor is the same number as current cell -> we can move!
                if x + 1 < self.width {
                    let neighbor_idx = this_idx + 1;
                    if self.cells[this_idx] == self.cells[neighbor_idx] {
                        return true;
                    }
                }
                // ...if the bottom neighbor is the same number as current cell -> we can move!
                if y + 1 < self.height {
                    let neighbor_idx = this_idx + self.width;
                    if self.cells[this_idx] == self.cells[neighbor_idx] {
                        return true;
                    }
                }
            }
        }

        // no free cells + no equal-valued cells adjacent to each other -> no move possible!
        false
    }

    fn handle_single_cell_move(&mut self, coordinate: Coordinate, mv: Move) -> bool {
        let mut moved = false;

        let (x_offset, y_offset) = match mv {
            Move::Left => (1_isize, 0_isize),
            Move::Right => (-1, 0),
            Move::Up => (0, 1),
            Move::Down => (0, -1),
        };

        let target_idx = coordinate.idx(self);
        let mut neighbor = coordinate;

        loop {
            match neighbor.offset(x_offset, y_offset, self) {
                Ok(n) => neighbor = n,
                Err(_) => return moved,
            }

            if self.cells[neighbor.idx(self)] == 0 {
                continue;
            }

            let neighbor_idx = neighbor.idx(self);
            let target_empty = self.cells[target_idx] == 0;

            if !target_empty && self.cells[target_idx] != self.cells[neighbor_idx] {
                return moved;
            }

            if target_empty || self.cells[target_idx] == self.cells[neighbor_idx] {
                self.cells[target_idx] += self.cells[neighbor_idx];
                self.cells[neighbor_idx] = 0;
                moved = true;

                if !target_empty {
                    return moved;
                }
            }
        }
    }

    pub fn do_move(&mut self, mv: Move) -> bool {
        let mut tiles_moved = 0;

        let (y_start, y_end, y_step) = match mv {
            Move::Up => (0, self.height - 1, 1_isize),
            Move::Down => (self.height - 1, 0, -1_isize),
            _ => (0, self.height, 1_isize),
        };

        let (x_start, x_end, x_step) = match mv {
            Move::Left => (0, self.width - 1, 1_isize),
            Move::Right => (self.width - 1, 0, -1_isize),
            _ => (0, self.width, 1_isize),
        };

        let mut y = y_start;

        while y != y_end {
            let mut x = x_start;

            while x != x_end {
                if self.handle_single_cell_move(Coordinate::from_x_y(x, y), mv) {
                    tiles_moved += 1;
                }

                x = usize::try_from(isize::try_from(x).expect("Integer overflow!") + x_step)
                    .expect("Integer overflow!");
            }

            y = usize::try_from(isize::try_from(y).expect("Integer overflow!") + y_step)
                .expect("Integer overflow!");
        }

        tiles_moved > 0
    }
}

#[derive(PartialEq, Clone, Copy)]
pub enum Move {
    Up,
    Down,
    Left,
    Right,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default() {
        let b = Board::default();

        assert_eq!(b.width(), 4);
        assert_eq!(b.height(), 4);

        assert_eq!(b.cells().len(), 16);
    }

    #[test]
    fn test_from_str() -> Result<()> {
        let b = Board::try_from_str(
            "1  2  3  4
             5  6  7  8
             9 10 11 12
            13 14 15 16",
        )?;

        assert_eq!(b.width(), 4);
        assert_eq!(b.height(), 4);
        assert_eq!(
            b.cells(),
            &vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]
        );

        assert_eq!(b.free_cells().len(), 0);

        Ok(())
    }

    #[test]
    fn test_add_tile() -> Result<()> {
        let mut b = Board::default();

        for i in 1..=16 {
            b.add_tile()?;
            assert_eq!(b.free_cells().len(), b.cells().len() - i);
        }

        assert!(b.add_tile().is_err());

        for _ in 0..100 {
            let mut b = Board::try_from_str("0")?;
            b.add_tile()?;
            assert_eq!(b.free_cells().len(), 0);
            assert!(b.cells[0] == 2 || b.cells[0] == 4);
        }

        Ok(())
    }

    #[test]
    fn test_can_move() -> Result<()> {
        let b = Board::try_from_str(
            "1 2
             3 4",
        )?;
        assert!(!b.can_move());

        let b = Board::try_from_str(
            "1 1
             2 3",
        )?;
        assert!(b.can_move());

        let b = Board::try_from_str(
            "1 2
             1 5",
        )?;
        assert!(b.can_move());

        let b = Board::try_from_str(
            "1 2
             3 3",
        )?;
        assert!(b.can_move());

        let b = Board::try_from_str(
            "1 2
             3 2",
        )?;
        assert!(b.can_move());

        let b = Board::try_from_str(
            " 2   4    8   2
              4   8   16  32
              8  16  256 128
             64   2 1024 256",
        )?;
        assert!(!b.can_move());

        Ok(())
    }

    #[test]
    fn test_do_move() -> Result<()> {
        let start = Board::try_from_str(
            "1 1 0
             2 2 2
             2 2 3",
        )?;

        let mut b = start.clone();
        b.do_move(Move::Left);
        assert_eq!(b.cells(), vec![2, 0, 0, 4, 2, 0, 4, 3, 0]);

        let mut b = start.clone();
        b.do_move(Move::Right);
        assert_eq!(b.cells(), vec![0, 0, 2, 0, 2, 4, 0, 4, 3]);

        let mut b = start.clone();
        b.do_move(Move::Up);
        assert_eq!(b.cells(), vec![1, 1, 2, 4, 4, 3, 0, 0, 0]);

        let mut b = start.clone();
        b.do_move(Move::Down);
        assert_eq!(b.cells(), vec![0, 0, 0, 1, 1, 2, 4, 4, 3]);

        let mut b = Board::try_from_str("2 2 2 2 2 2 2 2")?;
        b.do_move(Move::Left);
        assert_eq!(b.cells(), vec![4, 4, 4, 4, 0, 0, 0, 0]);

        b.do_move(Move::Right);
        assert_eq!(b.cells(), vec![0, 0, 0, 0, 0, 0, 8, 8]);
        b.do_move(Move::Left);
        assert_eq!(b.cells(), vec![16, 0, 0, 0, 0, 0, 0, 0]);
        b.do_move(Move::Right);
        assert_eq!(b.cells(), vec![0, 0, 0, 0, 0, 0, 0, 16]);
        b.do_move(Move::Up);
        assert_eq!(b.cells(), vec![0, 0, 0, 0, 0, 0, 0, 16]);
        b.do_move(Move::Down);
        assert_eq!(b.cells(), vec![0, 0, 0, 0, 0, 0, 0, 16]);

        Ok(())
    }
}
