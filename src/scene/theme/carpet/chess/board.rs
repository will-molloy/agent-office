//! A chessboard, and the game its players replay.
//!
//! The players follow Morphy's Opera Game move by move, so every position is
//! a pure function of how many plies have been played.

/// A square as `(file, rank)`, each from 0 (`a` and rank 1) to 7.
pub type Square = (u8, u8);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    White,
    Black,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Piece {
    pub side: Side,
    pub kind: Kind,
}

/// A piece moving from one square to another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    pub from: Square,
    pub to: Square,
}

const fn square(file: u8, rank: u8) -> Square {
    (file - b'a', rank - b'1')
}

/// The move written as its two squares, such as `"e2e4"`.
const fn mv(text: &str) -> Move {
    let b = text.as_bytes();
    Move {
        from: square(b[0], b[1]),
        to: square(b[2], b[3]),
    }
}

/// How many plies the game has.
pub const PLIES: usize = 33;

/// White's and black's moves in turn, ending in the mate.
pub const GAME: [Move; PLIES] = [
    mv("e2e4"),
    mv("e7e5"),
    mv("g1f3"),
    mv("d7d6"),
    mv("d2d4"),
    mv("c8g4"),
    mv("d4e5"),
    mv("g4f3"),
    mv("d1f3"),
    mv("d6e5"),
    mv("f1c4"),
    mv("g8f6"),
    mv("f3b3"),
    mv("d8e7"),
    mv("b1c3"),
    mv("c7c6"),
    mv("c1g5"),
    mv("b7b5"),
    mv("c3b5"),
    mv("c6b5"),
    mv("c4b5"),
    mv("b8d7"),
    mv("e1c1"),
    mv("a8d8"),
    mv("d1d7"),
    mv("d8d7"),
    mv("h1d1"),
    mv("e7e6"),
    mv("b5d7"),
    mv("f6d7"),
    mv("b3b8"),
    mv("d7b8"),
    mv("d1d8"),
];

/// The side that plays ply `ply`, counting from 0.
pub const fn mover(ply: usize) -> Side {
    match ply % 2 {
        0 => Side::White,
        _ => Side::Black,
    }
}

/// The pieces on the board's squares.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Board([Option<Piece>; 64]);

impl Board {
    /// The pieces before the first move.
    pub fn start() -> Board {
        const BACK: [Kind; 8] = [
            Kind::Rook,
            Kind::Knight,
            Kind::Bishop,
            Kind::Queen,
            Kind::King,
            Kind::Bishop,
            Kind::Knight,
            Kind::Rook,
        ];
        let mut board = Board([None; 64]);
        for (file, kind) in (0..8).zip(BACK) {
            for (side, back, front) in [(Side::White, 0, 1), (Side::Black, 7, 6)] {
                board.put((file, back), Some(Piece { side, kind }));
                let kind = Kind::Pawn;
                board.put((file, front), Some(Piece { side, kind }));
            }
        }
        board
    }

    /// The pieces after the first `plies` plies of the game.
    pub fn after(plies: usize) -> Board {
        let mut board = Board::start();
        for m in &GAME[..plies.min(PLIES)] {
            board.play(*m);
        }
        board
    }

    pub fn at(&self, (file, rank): Square) -> Option<Piece> {
        self.0[usize::from(rank) * 8 + usize::from(file)]
    }

    fn put(&mut self, (file, rank): Square, piece: Option<Piece>) {
        self.0[usize::from(rank) * 8 + usize::from(file)] = piece;
    }

    /// Moves a piece, and the rook beside a king that castles.
    fn play(&mut self, m: Move) {
        let piece = self.at(m.from);
        self.put(m.from, None);
        self.put(m.to, piece);
        let castles = piece.is_some_and(|p| p.kind == Kind::King) && m.from.0.abs_diff(m.to.0) == 2;
        if castles {
            let rank = m.from.1;
            let (from, to) = match m.to.0 > m.from.0 {
                true => (7, m.to.0 - 1),
                false => (0, m.to.0 + 1),
            };
            let rook = self.at((from, rank));
            self.put((from, rank), None);
            self.put((to, rank), rook);
        }
    }

    /// The board with `square` emptied.
    pub fn without(mut self, square: Square) -> Board {
        self.put(square, None);
        self
    }

    /// Every piece with its square, files from the far side first so that
    /// nearer pieces draw over farther ones.
    pub fn pieces(&self) -> impl Iterator<Item = (Square, Piece)> + '_ {
        (0..8u8)
            .flat_map(|file| (0..8u8).map(move |rank| (file, rank)))
            .filter_map(|square| Some((square, self.at(square)?)))
    }
}

/// The pieces each side has lost after `plies` plies, in the order they were
/// taken: white's, then black's.
pub fn captured(plies: usize) -> [Vec<Kind>; 2] {
    let mut board = Board::start();
    let mut lost = [Vec::new(), Vec::new()];
    for m in &GAME[..plies.min(PLIES)] {
        if let Some(taken) = board.at(m.to) {
            lost[usize::from(taken.side == Side::Black)].push(taken.kind);
        }
        board.play(*m);
    }
    lost
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clear_between(board: &Board, from: Square, to: Square) -> bool {
        let step = |a: u8, b: u8| (i16::from(b) - i16::from(a)).signum();
        let (df, dr) = (step(from.0, to.0), step(from.1, to.1));
        let mut at = (i16::from(from.0) + df, i16::from(from.1) + dr);
        while at != (i16::from(to.0), i16::from(to.1)) {
            if board.at((at.0 as u8, at.1 as u8)).is_some() {
                return false;
            }
            at = (at.0 + df, at.1 + dr);
        }
        true
    }

    fn legal(board: &Board, side: Side, m: Move) -> bool {
        let Some(piece) = board.at(m.from) else {
            return false;
        };
        let target = board.at(m.to);
        let (df, dr) = (m.from.0.abs_diff(m.to.0), m.from.1.abs_diff(m.to.1));
        let forward = match side {
            Side::White => i16::from(m.to.1) - i16::from(m.from.1),
            Side::Black => i16::from(m.from.1) - i16::from(m.to.1),
        };
        let geometry = match piece.kind {
            Kind::Pawn => match (df, forward, target) {
                (0, 1, None) => true,
                (0, 2, None) => {
                    m.from.1 == [1, 6][usize::from(side == Side::Black)]
                        && clear_between(board, m.from, m.to)
                }
                (1, 1, Some(_)) => true,
                _ => false,
            },
            Kind::Knight => (df, dr) == (1, 2) || (df, dr) == (2, 1),
            Kind::Bishop => df == dr && clear_between(board, m.from, m.to),
            Kind::Rook => (df == 0 || dr == 0) && clear_between(board, m.from, m.to),
            Kind::Queen => (df == dr || df == 0 || dr == 0) && clear_between(board, m.from, m.to),
            Kind::King => (df <= 1 && dr <= 1) || (dr == 0 && df == 2),
        };
        piece.side == side && geometry && target.is_none_or(|t| t.side != side)
    }

    #[test]
    fn every_move_of_the_game_is_a_legal_piece_move_by_the_side_to_play() {
        let mut board = Board::start();
        for (ply, m) in GAME.iter().enumerate() {
            assert!(legal(&board, mover(ply), *m), "ply {ply}: {m:?}");
            board.play(*m);
        }
    }

    #[test]
    fn each_side_loses_six_pieces_and_the_mate_leaves_ten_each() {
        let [white, black] = captured(PLIES);

        assert_eq!(
            white,
            [
                Kind::Knight,
                Kind::Pawn,
                Kind::Knight,
                Kind::Rook,
                Kind::Bishop,
                Kind::Queen
            ]
        );
        assert_eq!(
            black,
            [
                Kind::Pawn,
                Kind::Bishop,
                Kind::Pawn,
                Kind::Pawn,
                Kind::Knight,
                Kind::Rook
            ]
        );
        let end = Board::after(PLIES);
        let count = |side| end.pieces().filter(|(_, p)| p.side == side).count();
        assert_eq!([count(Side::White), count(Side::Black)], [10, 10]);
    }

    #[test]
    fn castling_long_moves_the_rook_beside_the_king() {
        let board = Board::after(23);

        let rook = Piece {
            side: Side::White,
            kind: Kind::Rook,
        };
        assert_eq!(board.at(square(b'd', b'1')), Some(rook));
        assert_eq!(board.at(square(b'a', b'1')), None);
        assert_eq!(
            board.at(square(b'c', b'1')).map(|p| p.kind),
            Some(Kind::King)
        );
    }

    #[test]
    fn the_game_ends_with_the_rook_on_the_back_rank_beside_the_black_king() {
        let end = Board::after(PLIES);

        let rook = Piece {
            side: Side::White,
            kind: Kind::Rook,
        };
        assert_eq!(end.at(square(b'd', b'8')), Some(rook));
        assert_eq!(end.at(square(b'e', b'8')).map(|p| p.kind), Some(Kind::King));
    }
}
