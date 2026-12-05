use crate::board::{Board, Cell, HEIGHT, WIDTH};

pub struct Piece {
    pub kind: Cell,
    pub x: i32, // Could be partially Up from the board
    pub y: i32, // Could be negative
}

const KINDS: [Cell; 7] = [
    Cell::I,
    Cell::O,
    Cell::T,
    Cell::S,
    Cell::Z,
    Cell::J,
    Cell::L,
];

pub fn cells(kind: Cell) -> [(i32, i32); 4] {
    match kind {
        Cell::T => [(1, 0), (0, 1), (1, 1), (2, 1)],
        Cell::I => [(0, 1), (1, 1), (2, 1), (3, 1)],
        Cell::O => [(1, 0), (2, 0), (1, 1), (2, 1)],
        Cell::S => [(1, 0), (2, 0), (0, 1), (1, 1)],
        Cell::Z => [(1, 0), (0, 0), (1, 1), (2, 1)],
        Cell::J => [(0, 0), (0, 1), (1, 1), (2, 1)],
        Cell::L => [(2, 0), (0, 1), (1, 1), (2, 1)],
    }
}

pub fn can_place(board: &Board, piece: &Piece, new_x: i32, new_y: i32) -> bool {
    for (dx, dy) in cells(piece.kind) {
        let x = new_x + dx;
        let y = new_y + dy;
        if x < 0
            || x >= WIDTH as i32
            || y >= HEIGHT as i32
            || (y >= 0 && board.cell(x as usize, y as usize).is_some())
        {
            return false;
        }
    }
    true
}

impl Piece {
    pub fn lock(&self, board: &mut Board) {
        for (dx, dy) in cells(self.kind) {
            board.set(
                (self.x + dx) as usize,
                (self.y + dy) as usize,
                Some(self.kind),
            );
        }
    }

    pub fn random() -> Self {
        use rand::RngExt;
        let mut r = rand::rng();
        let kind = KINDS[r.random_range(0..KINDS.len())];

        Piece { kind, x: 3, y: 0 }
    }

    fn available_bottom(&self, board: &Board) -> i32 {
        let mut current_y = self.y;
        while can_place(board, self, self.x, current_y + 1) {
            current_y += 1;
        }
        current_y
    }

    pub fn place_at_bottom(&mut self, board: &mut Board) {
        self.y = self.available_bottom(board);
        self.lock(board);
    }
}
