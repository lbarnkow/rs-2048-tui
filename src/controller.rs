use crate::board::{Board, Move};

pub struct Controller {
    board: Board,
    moves: usize,
    // TODO: score
}

impl Controller {
    pub fn new() -> Self {
        let mut board = Board::default();
        // TODO
        let _ = board.add_tile();
        let _ = board.add_tile();

        Self { board, moves: 0 }
    }

    pub fn do_move(&mut self, mv: Move) {
        if self.board.do_move(mv) {
            self.moves += 1;
            if self.board.has_free_cells() {
                let _ = self.board.add_tile();
            }
        }
    }

    pub fn board(&self) -> &Board {
        &self.board
    }
}
