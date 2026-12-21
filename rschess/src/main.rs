fn main() {
  uci_loop();
}

pub type Bitboard = u64;

macro_rules! define_squares {
    // Base case: no more identifiers left
    (@step $idx:expr,) => {};

    // Recursive step: define the current constant and increment the index
    (@step $idx:expr, $name:ident $(, $rest:ident)*) => {
        pub const $name: usize = $idx;
        define_squares!(@step $idx + 1, $($rest),*);
    };

    // Entry point: start counting from 0
    ($($name:ident),* $(,)?) => {
        define_squares!(@step 0, $($name),*);
    };
}

// Generate A1 = 0 through H8 = 63 (Little-Endian Rank-File mapping)
define_squares!(
  A1, B1, C1, D1, E1, F1, G1, H1, A2, B2, C2, D2, E2, F2, G2, H2, A3, B3, C3,
  D3, E3, F3, G3, H3, A4, B4, C4, D4, E4, F4, G4, H4, A5, B5, C5, D5, E5, F5,
  G5, H5, A6, B6, C6, D6, E6, F6, G6, H6, A7, B7, C7, D7, E7, F7, G7, H7, A8,
  B8, C8, D8, E8, F8, G8, H8,
);

// File masks (A = 0, H = 7)
pub const FILE_A: Bitboard = 0x0101_0101_0101_0101;
pub const FILE_B: Bitboard = FILE_A << 1;
pub const FILE_C: Bitboard = FILE_A << 2;
pub const FILE_D: Bitboard = FILE_A << 3;
pub const FILE_E: Bitboard = FILE_A << 4;
pub const FILE_F: Bitboard = FILE_A << 5;
pub const FILE_G: Bitboard = FILE_A << 6;
pub const FILE_H: Bitboard = FILE_A << 7;

// Combined edge masks for 2-square horizontal knight jumps
pub const NOT_FILE_A: Bitboard = !FILE_A;
pub const NOT_FILE_H: Bitboard = !FILE_H;
pub const NOT_FILE_AB: Bitboard = !(FILE_A | FILE_B);
pub const NOT_FILE_GH: Bitboard = !(FILE_G | FILE_H);

// Rank masks (Rank 1 = 0, Rank 8 = 7)
pub const RANK_1: Bitboard = 0x0000_0000_0000_00FF;
pub const RANK_2: Bitboard = RANK_1 << 8;
pub const RANK_3: Bitboard = RANK_1 << 16;
pub const RANK_4: Bitboard = RANK_1 << 24;
pub const RANK_5: Bitboard = RANK_1 << 32;
pub const RANK_6: Bitboard = RANK_1 << 40;
pub const RANK_7: Bitboard = RANK_1 << 48;
pub const RANK_8: Bitboard = RANK_1 << 56;

/// Sets the bit at `ix` to 1.
#[inline(always)]
pub const fn set_bit(bb: Bitboard, ix: usize) -> Bitboard {
  bb | (1u64 << ix)
}

/// Returns `true` if the bit at `ix` is 1, `false` otherwise.
#[inline(always)]
pub const fn get_bit(bb: Bitboard, ix: usize) -> bool {
  (bb & (1u64 << ix)) != 0
}

/// Clears the bit at `ix` (sets it to 0).
#[inline(always)]
pub const fn clear_bit(bb: Bitboard, ix: usize) -> Bitboard {
  bb & !(1u64 << ix)
}

/// Toggles (flips) the bit at `ix`.
#[inline(always)]
pub const fn flip_bit(bb: Bitboard, ix: usize) -> Bitboard {
  bb ^ (1u64 << ix)
}

/// Returns the index (0..=63) of the least significant set bit.
/// Note: Returns 64 if `bb` is 0.
#[inline(always)]
pub const fn lsb_bit(bb: Bitboard) -> usize {
  bb.trailing_zeros() as usize
}

/// Returns the index (0..=63) of the most significant set bit.
/// Note: Avoid calling with `bb == 0`, as `63 - 64` will underflow/panic in
/// debug mode.
#[inline(always)]
pub const fn msb_bit(bb: Bitboard) -> usize {
  63 - (bb.leading_zeros() as usize)
}

/// Clears the least significant set bit and returns its index (0..=63).
/// Note: Avoid calling with `bb == 0`, as `bb - 1` will underflow/panic in
/// debug mode.
#[inline(always)]
pub const fn pop_lsb(bb: &mut Bitboard) -> usize {
  let lsb = lsb_bit(*bb);
  *bb &= *bb - 1;
  lsb
}

/// Prints an 8x8 ASCII representation of the bitboard from Rank 8 down to Rank
/// 1.
pub fn print_bitboard(bb: Bitboard) {
  println!();
  for rank in (0..8).rev() {
    print!("{}  ", rank + 1);
    for file in 0..8 {
      let sq = rank * 8 + file;
      let symbol = if get_bit(bb, sq) { '1' } else { '.' };
      print!("{} ", symbol);
    }
    println!();
  }
  println!("\n   a b c d e f g h");
  println!("   Bitboard: {:#018x}\n", bb);
}

const fn generate_knight_attacks() -> [Bitboard; 64] {
  let mut attacks = [0; 64];
  let mut sq = 0;

  while sq < 64 {
    let bb = 1u64 << sq;
    let mut mask = 0;

    // North-North-East (+17) & North-North-West (+15)
    mask |= (bb & NOT_FILE_H) << 17;
    mask |= (bb & NOT_FILE_A) << 15;

    // North-East-East (+10) & North-West-West (+6)
    mask |= (bb & NOT_FILE_GH) << 10;
    mask |= (bb & NOT_FILE_AB) << 6;

    // South-South-West (-17) & South-South-East (-15)
    mask |= (bb & NOT_FILE_A) >> 17;
    mask |= (bb & NOT_FILE_H) >> 15;

    // South-West-West (-10) & South-East-East (-6)
    mask |= (bb & NOT_FILE_AB) >> 10;
    mask |= (bb & NOT_FILE_GH) >> 6;

    attacks[sq] = mask;
    sq += 1;
  }

  attacks
}

const fn generate_king_attacks() -> [Bitboard; 64] {
  let mut attacks = [0; 64];
  let mut sq = 0;

  while sq < 64 {
    let bb = 1u64 << sq;
    let mut mask = 0;

    // Horizontal steps
    let east = (bb & NOT_FILE_H) << 1;
    let west = (bb & NOT_FILE_A) >> 1;
    mask |= east | west;

    // Vertical and diagonal steps (combining current + east + west)
    let row = bb | east | west;
    mask |= row << 8; // North, North-East, North-West
    mask |= row >> 8; // South, South-East, South-West

    attacks[sq] = mask;
    sq += 1;
  }

  attacks
}

pub const KNIGHT_ATTACKS: [Bitboard; 64] = generate_knight_attacks();
pub const KING_ATTACKS: [Bitboard; 64] = generate_king_attacks();

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Color {
  White = 0,
  Black = 1,
}

impl Color {
  #[inline(always)]
  pub const fn flip(self) -> Self {
    match self {
      Color::White => Color::Black,
      Color::Black => Color::White,
    }
  }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Piece {
  Pawn = 0,
  Knight = 1,
  Bishop = 2,
  Rook = 3,
  Queen = 4,
  King = 5,
}

/// Bitflags for castling availability stored in a single `u8`.
pub const CASTLE_WK: u8 = 0b0001; // White Kingside
pub const CASTLE_WQ: u8 = 0b0010; // White Queenside
pub const CASTLE_BK: u8 = 0b0100; // Black Kingside
pub const CASTLE_BQ: u8 = 0b1000; // Black Queenside

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Board {
  /// Indexed as `pieces[color as usize][piece as usize]`
  pub pieces:          [[Bitboard; 6]; 2],
  /// Indexed as `occupancies[Color::White]`, `occupancies[Color::Black]`, and
  /// `occupancies[2]` (Both)
  pub occupancies:     [Bitboard; 3],
  pub side_to_move:    Color,
  pub castling_rights: u8,
  pub en_passant:      Option<usize>,
  pub halfmove_clock:  u16,
  pub fullmove_number: u16,
  pub hash:            u64,
}

impl Board {
  /// Creates an empty board.
  pub const fn empty() -> Self {
    Self {
      pieces:          [[0; 6]; 2],
      occupancies:     [0; 3],
      side_to_move:    Color::White,
      castling_rights: 0,
      en_passant:      None,
      halfmove_clock:  0,
      fullmove_number: 1,
      hash:            0,
    }
  }

  /// Creates a board initialized to the standard chess starting position.
  pub fn start_pos() -> Self {
    let mut board = Self::empty();

    // White pieces
    board.pieces[Color::White as usize][Piece::Pawn as usize] = RANK_2;
    board.pieces[Color::White as usize][Piece::Rook as usize] =
      (1 << A1) | (1 << H1);
    board.pieces[Color::White as usize][Piece::Knight as usize] =
      (1 << B1) | (1 << G1);
    board.pieces[Color::White as usize][Piece::Bishop as usize] =
      (1 << C1) | (1 << F1);
    board.pieces[Color::White as usize][Piece::Queen as usize] = 1 << D1;
    board.pieces[Color::White as usize][Piece::King as usize] = 1 << E1;

    // Black pieces
    board.pieces[Color::Black as usize][Piece::Pawn as usize] = RANK_7;
    board.pieces[Color::Black as usize][Piece::Rook as usize] =
      (1 << A8) | (1 << H8);
    board.pieces[Color::Black as usize][Piece::Knight as usize] =
      (1 << B8) | (1 << G8);
    board.pieces[Color::Black as usize][Piece::Bishop as usize] =
      (1 << C8) | (1 << F8);
    board.pieces[Color::Black as usize][Piece::Queen as usize] = 1 << D8;
    board.pieces[Color::Black as usize][Piece::King as usize] = 1 << E8;

    board.castling_rights = CASTLE_WK | CASTLE_WQ | CASTLE_BK | CASTLE_BQ;
    board.update_occupancies();
    board.hash = board.compute_hash();
    board
  }

  /// Recomputes White, Black, and combined occupancy bitboards from piece
  /// bitboards.
  pub const fn update_occupancies(&mut self) {
    let mut white = 0;
    let mut black = 0;
    let mut p = 0;

    while p < 6 {
      white |= self.pieces[Color::White as usize][p];
      black |= self.pieces[Color::Black as usize][p];
      p += 1;
    }

    self.occupancies[Color::White as usize] = white;
    self.occupancies[Color::Black as usize] = black;
    self.occupancies[2] = white | black;
  }

  /// Helper to get all occupied squares on the board.
  #[inline(always)]
  pub const fn all_pieces(&self) -> Bitboard {
    self.occupancies[2]
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_square_constants() {
    assert_eq!(A1, 0);
    assert_eq!(H1, 7);
    assert_eq!(A2, 8);
    assert_eq!(E4, 28);
    assert_eq!(D5, 35);
    assert_eq!(A8, 56);
    assert_eq!(H8, 63);
  }

  #[test]
  fn test_set_and_get_bit() {
    let mut bb: Bitboard = 0;
    assert!(!get_bit(bb, A1));
    assert!(!get_bit(bb, H8));

    bb = set_bit(bb, A1);
    bb = set_bit(bb, E4);
    bb = set_bit(bb, H8);

    assert!(get_bit(bb, A1));
    assert!(get_bit(bb, E4));
    assert!(get_bit(bb, H8));
    assert!(!get_bit(bb, D4));

    // Setting an already-set bit is idempotent
    assert_eq!(set_bit(bb, E4), bb);
  }

  #[test]
  fn test_clear_bit() {
    let mut bb: Bitboard = 0;
    bb = set_bit(bb, C3);
    bb = set_bit(bb, F6);

    bb = clear_bit(bb, C3);
    assert!(!get_bit(bb, C3));
    assert!(get_bit(bb, F6));

    // Clearing an already-clear bit is idempotent
    assert_eq!(clear_bit(bb, C3), bb);
  }

  #[test]
  fn test_flip_bit() {
    let mut bb: Bitboard = 0;

    bb = flip_bit(bb, G1);
    assert!(get_bit(bb, G1));

    bb = flip_bit(bb, G1);
    assert!(!get_bit(bb, G1));
    assert_eq!(bb, 0);
  }

  #[test]
  fn test_lsb_and_msb_bit() {
    assert_eq!(lsb_bit(0), 64);

    let mut bb: Bitboard = 0;
    bb = set_bit(bb, B2); // 9
    bb = set_bit(bb, E4); // 28
    bb = set_bit(bb, G7); // 54

    assert_eq!(lsb_bit(bb), B2);
    assert_eq!(msb_bit(bb), G7);

    // Single bit set: lsb and msb must match
    let single = set_bit(0, D5);
    assert_eq!(lsb_bit(single), D5);
    assert_eq!(msb_bit(single), D5);
  }

  #[test]
  fn test_pop_lsb() {
    let mut bb: Bitboard = 0;
    bb = set_bit(bb, A1); // 0
    bb = set_bit(bb, E4); // 28
    bb = set_bit(bb, H8); // 63

    assert_eq!(pop_lsb(&mut bb), A1);
    assert!(!get_bit(bb, A1));

    assert_eq!(pop_lsb(&mut bb), E4);
    assert!(!get_bit(bb, E4));

    assert_eq!(pop_lsb(&mut bb), H8);
    assert_eq!(bb, 0);
  }

  #[test]
  fn test_print_bitboard_does_not_panic() {
    let bb = set_bit(set_bit(0, E2), E4);
    print_bitboard(bb);
  }
}

#[cfg(test)]
mod board_tests {
  use super::*;

  #[test]
  fn test_file_and_rank_masks() {
    assert_eq!(FILE_A & RANK_1, 1 << A1);
    assert_eq!(FILE_H & RANK_8, 1 << H8);
    assert_eq!(FILE_E & RANK_4, 1 << E4);
    assert_eq!((FILE_A | FILE_B) & NOT_FILE_AB, 0);
    assert_eq!((FILE_G | FILE_H) & NOT_FILE_GH, 0);
  }

  #[test]
  fn test_knight_attacks() {
    // Center square E4 should have all 8 jumps
    let e4_attacks = KNIGHT_ATTACKS[E4];
    assert_eq!(e4_attacks.count_ones(), 8);
    for &sq in &[D6, F6, C5, G5, C3, G3, D2, F2] {
      assert!(get_bit(e4_attacks, sq));
    }

    // Corner square A1 should only jump to B3 and C2 (no edge wrapping)
    let a1_attacks = KNIGHT_ATTACKS[A1];
    assert_eq!(a1_attacks.count_ones(), 2);
    assert!(get_bit(a1_attacks, B3));
    assert!(get_bit(a1_attacks, C2));

    // Edge square H4 should only jump to G6, F5, F3, G2
    let h4_attacks = KNIGHT_ATTACKS[H4];
    assert_eq!(h4_attacks.count_ones(), 4);
    for &sq in &[G6, F5, F3, G2] {
      assert!(get_bit(h4_attacks, sq));
    }
  }

  #[test]
  fn test_king_attacks() {
    // Center square D4 should have all 8 adjacent squares
    let d4_attacks = KING_ATTACKS[D4];
    assert_eq!(d4_attacks.count_ones(), 8);
    for &sq in &[C5, D5, E5, C4, E4, C3, D3, E3] {
      assert!(get_bit(d4_attacks, sq));
    }

    // Corner square H8 should only reach G8, G7, H7 (no overflow or wrap)
    let h8_attacks = KING_ATTACKS[H8];
    assert_eq!(h8_attacks.count_ones(), 3);
    assert!(get_bit(h8_attacks, G8));
    assert!(get_bit(h8_attacks, G7));
    assert!(get_bit(h8_attacks, H7));
  }

  #[test]
  fn test_start_pos() {
    let board = Board::start_pos();

    assert_eq!(
      board.occupancies[Color::White as usize],
      RANK_1 | RANK_2
    );
    assert_eq!(
      board.occupancies[Color::Black as usize],
      RANK_7 | RANK_8
    );
    assert_eq!(board.all_pieces().count_ones(), 32);
    assert_eq!(board.side_to_move, Color::White);
    assert_eq!(board.castling_rights, 0b1111);
    assert_eq!(board.en_passant, None);
  }
}

const fn generate_pawn_attacks() -> [[Bitboard; 64]; 2] {
  let mut attacks = [[0; 64]; 2];
  let mut sq = 0;

  while sq < 64 {
    let bb = 1u64 << sq;

    // White pawns attack North-East (+9) and North-West (+7)
    attacks[Color::White as usize][sq] =
      ((bb & NOT_FILE_H) << 9) | ((bb & NOT_FILE_A) << 7);

    // Black pawns attack South-West (-9) and South-East (-7)
    attacks[Color::Black as usize][sq] =
      ((bb & NOT_FILE_A) >> 9) | ((bb & NOT_FILE_H) >> 7);

    sq += 1;
  }

  attacks
}

pub const PAWN_ATTACKS: [[Bitboard; 64]; 2] = generate_pawn_attacks();

/// Returns a bitboard of all destination squares for single pawn pushes.
#[inline(always)]
pub const fn pawn_single_pushes(
  pawns: Bitboard,
  empty: Bitboard,
  color: Color,
) -> Bitboard {
  match color {
    Color::White => (pawns << 8) & empty,
    Color::Black => (pawns >> 8) & empty,
  }
}

/// Returns a bitboard of all destination squares for double pawn pushes from
/// the starting rank.
#[inline(always)]
pub const fn pawn_double_pushes(
  pawns: Bitboard,
  empty: Bitboard,
  color: Color,
) -> Bitboard {
  let single = pawn_single_pushes(pawns, empty, color);
  match color {
    Color::White => ((single & RANK_3) << 8) & empty,
    Color::Black => ((single & RANK_6) >> 8) & empty,
  }
}

pub fn parse_square(s: &str) -> Result<usize, String> {
  let bytes = s.as_bytes();
  if bytes.len() != 2 {
    return Err(format!("Invalid square length: '{}'", s));
  }
  let file = match bytes[0] {
    b'a'..=b'h' => (bytes[0] - b'a') as usize,
    _ => return Err(format!("Invalid file in square: '{}'", s)),
  };
  let rank = match bytes[1] {
    b'1'..=b'8' => (bytes[1] - b'1') as usize,
    _ => return Err(format!("Invalid rank in square: '{}'", s)),
  };
  Ok(rank * 8 + file)
}

impl Board {
  /// Parses a standard Forsyth-Edwards Notation (FEN) string into a `Board`.
  pub fn from_fen(fen: &str) -> Result<Self, String> {
    let parts: Vec<&str> = fen.split_whitespace().collect();
    if parts.len() < 4 {
      return Err("FEN must contain at least 4 space-separated fields".into());
    }

    let mut board = Self::empty();

    // 1. Piece placement (Rank 8 down to Rank 1)
    let ranks: Vec<&str> = parts[0].split('/').collect();
    if ranks.len() != 8 {
      return Err(
        "FEN piece placement must have 8 ranks separated by '/'".into(),
      );
    }

    for (i, rank_str) in ranks.iter().enumerate() {
      let rank = 7 - i;
      let mut file = 0usize;

      for ch in rank_str.chars() {
        if let Some(skip) = ch.to_digit(10) {
          file += skip as usize;
        } else {
          if file >= 8 {
            return Err(format!("Too many files in rank '{}'", rank_str));
          }
          let (color, piece) = match ch {
            'P' => (Color::White, Piece::Pawn),
            'N' => (Color::White, Piece::Knight),
            'B' => (Color::White, Piece::Bishop),
            'R' => (Color::White, Piece::Rook),
            'Q' => (Color::White, Piece::Queen),
            'K' => (Color::White, Piece::King),
            'p' => (Color::Black, Piece::Pawn),
            'n' => (Color::Black, Piece::Knight),
            'b' => (Color::Black, Piece::Bishop),
            'r' => (Color::Black, Piece::Rook),
            'q' => (Color::Black, Piece::Queen),
            'k' => (Color::Black, Piece::King),
            _ => return Err(format!("Invalid piece character '{}'", ch)),
          };
          let sq = rank * 8 + file;
          board.pieces[color as usize][piece as usize] =
            set_bit(board.pieces[color as usize][piece as usize], sq);
          file += 1;
        }
      }

      if file != 8 {
        return Err(format!("Rank '{}' does not sum to 8 squares", rank_str));
      }
    }

    // 2. Side to move
    board.side_to_move = match parts[1] {
      "w" => Color::White,
      "b" => Color::Black,
      _ => return Err(format!("Invalid active color '{}'", parts[1])),
    };

    // 3. Castling availability
    if parts[2] != "-" {
      for ch in parts[2].chars() {
        match ch {
          'K' => board.castling_rights |= CASTLE_WK,
          'Q' => board.castling_rights |= CASTLE_WQ,
          'k' => board.castling_rights |= CASTLE_BK,
          'q' => board.castling_rights |= CASTLE_BQ,
          _ => return Err(format!("Invalid castling character '{}'", ch)),
        }
      }
    }

    // 4. En passant target square
    if parts[3] != "-" {
      board.en_passant = Some(parse_square(parts[3])?);
    }

    // 5. Halfmove clock (optional in some minimal FEN strings, defaults to 0)
    if let Some(hm) = parts.get(4) {
      board.halfmove_clock = hm
        .parse()
        .map_err(|_| format!("Invalid halfmove clock '{}'", hm))?;
    }

    // 6. Fullmove number (optional, defaults to 1)
    if let Some(fm) = parts.get(5) {
      board.fullmove_number = fm
        .parse()
        .map_err(|_| format!("Invalid fullmove number '{}'", fm))?;
    }

    board.update_occupancies();
    board.hash = board.compute_hash();
    Ok(board)
  }
}

#[cfg(test)]
mod movegen_and_fen_tests {
  use super::*;

  #[test]
  fn test_pawn_attacks_and_pushes() {
    // White pawn on E4 attacks D5 and F5
    let w_e4 = PAWN_ATTACKS[Color::White as usize][E4];
    assert_eq!(w_e4.count_ones(), 2);
    assert!(get_bit(w_e4, D5));
    assert!(get_bit(w_e4, F5));

    // Edge wrap check: White pawn on A4 only attacks B5
    let w_a4 = PAWN_ATTACKS[Color::White as usize][A4];
    assert_eq!(w_a4, 1 << B5);

    // Black pawn on H5 only attacks G4
    let b_h5 = PAWN_ATTACKS[Color::Black as usize][H5];
    assert_eq!(b_h5, 1 << G4);

    // Single and double pushes from starting rank with a blocker on D3
    let pawns = (1 << E2) | (1 << D2);
    let empty = !(pawns | (1 << D3));

    assert_eq!(pawn_single_pushes(pawns, empty, Color::White), 1 << E3);
    assert_eq!(pawn_double_pushes(pawns, empty, Color::White), 1 << E4);
  }

  #[test]
  fn test_sliding_attacks() {
    // Rook on D4 with blockers on D6 and B4
    let blockers = (1 << D6) | (1 << B4);
    let r_att = rook_attacks(D4, blockers);

    // Should include blockers D6 and B4, stop before D7 and A4, and reach D1
    // and H4
    assert!(get_bit(r_att, D6));
    assert!(!get_bit(r_att, D7));
    assert!(get_bit(r_att, B4));
    assert!(!get_bit(r_att, A4));
    assert!(get_bit(r_att, D1));
    assert!(get_bit(r_att, H4));

    // Bishop on D4 with blocker on F6
    let b_att = bishop_attacks(D4, 1 << F6);
    assert!(get_bit(b_att, E5));
    assert!(get_bit(b_att, F6));
    assert!(!get_bit(b_att, G7));
    assert!(get_bit(b_att, A1));
    assert!(get_bit(b_att, A7));
    assert!(get_bit(b_att, G1));

    // Queen combines rook and bishop rays
    assert_eq!(
      queen_attacks(D4, blockers),
      r_att | bishop_attacks(D4, blockers)
    );
  }

  #[test]
  fn test_fen_parsing() {
    // Standard starting FEN must match Board::start_pos()
    let start_fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    let parsed_start = Board::from_fen(start_fen).expect("Valid starting FEN");
    assert_eq!(parsed_start, Board::start_pos());

    // Complex midgame position ("Kiwipete") with en passant and partial fields
    let kiwipete_fen =
      "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq e6 12 24";
    let kp = Board::from_fen(kiwipete_fen).expect("Valid Kiwipete FEN");

    assert_eq!(kp.side_to_move, Color::White);
    assert_eq!(
      kp.castling_rights,
      CASTLE_WK | CASTLE_WQ | CASTLE_BK | CASTLE_BQ
    );
    assert_eq!(kp.en_passant, Some(E6));
    assert_eq!(kp.halfmove_clock, 12);
    assert_eq!(kp.fullmove_number, 24);
    assert!(get_bit(
      kp.pieces[Color::White as usize][Piece::Queen as usize],
      F3
    ));
    assert!(get_bit(
      kp.pieces[Color::Black as usize][Piece::Bishop as usize],
      G7
    ));

    // Invalid FEN error handling
    assert!(Board::from_fen("invalid fen string").is_err());
    assert!(Board::from_fen("8/8/8/8/8/8/8/7 w - - 0 1").is_err());
  }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum MoveFlag {
  Quiet = 0,
  DoublePawnPush = 1,
  KingCastle = 2,
  QueenCastle = 3,
  Capture = 4,
  EnPassant = 5,
  PromoKnight = 8,
  PromoBishop = 9,
  PromoRook = 10,
  PromoQueen = 11,
  PromoCaptureKnight = 12,
  PromoCaptureBishop = 13,
  PromoCaptureRook = 14,
  PromoCaptureQueen = 15,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Move(pub u16);

impl Move {
  pub const fn new(from: usize, to: usize, flag: MoveFlag) -> Self {
    let raw = ((flag as u16) << 12)
      | (((to & 0x3F) as u16) << 6)
      | ((from & 0x3F) as u16);
    Self(raw)
  }

  #[inline(always)]
  pub const fn from(self) -> usize {
    (self.0 & 0x3F) as usize
  }

  #[inline(always)]
  pub const fn to(self) -> usize {
    ((self.0 >> 6) & 0x3F) as usize
  }

  #[inline(always)]
  pub const fn flag_bits(self) -> u16 {
    (self.0 >> 12) & 0x0F
  }

  #[inline(always)]
  pub const fn is_capture(self) -> bool {
    (self.flag_bits() & 0b0100) != 0
  }

  #[inline(always)]
  pub const fn is_promotion(self) -> bool {
    (self.flag_bits() & 0b1000) != 0
  }

  #[inline(always)]
  pub const fn promotion_piece(self) -> Option<Piece> {
    match self.flag_bits() & 0b0011 {
      0 => Some(Piece::Knight),
      1 => Some(Piece::Bishop),
      2 => Some(Piece::Rook),
      3 => Some(Piece::Queen),
      _ => None,
    }
  }
}

impl Board {
  /// Returns `true` if `sq` is attacked by `by_color`.
  pub fn is_square_attacked(&self, sq: usize, by_color: Color) -> bool {
    let by = by_color as usize;
    let occ = self.all_pieces();

    // Pawns: reverse lookup uses the defender's color table
    let defender = by_color.flip() as usize;
    if (PAWN_ATTACKS[defender][sq] & self.pieces[by][Piece::Pawn as usize]) != 0
    {
      return true;
    }

    // Knights
    if (KNIGHT_ATTACKS[sq] & self.pieces[by][Piece::Knight as usize]) != 0 {
      return true;
    }

    // Kings
    if (KING_ATTACKS[sq] & self.pieces[by][Piece::King as usize]) != 0 {
      return true;
    }

    // Rooks & Queens (orthogonal)
    let rq = self.pieces[by][Piece::Rook as usize]
      | self.pieces[by][Piece::Queen as usize];
    if (rook_attacks(sq, occ) & rq) != 0 {
      return true;
    }

    // Bishops & Queens (diagonal)
    let bq = self.pieces[by][Piece::Bishop as usize]
      | self.pieces[by][Piece::Queen as usize];
    if (bishop_attacks(sq, occ) & bq) != 0 {
      return true;
    }

    false
  }

  /// Returns the square of the king for `color`, if present.
  pub fn king_square(&self, color: Color) -> Option<usize> {
    let bb = self.pieces[color as usize][Piece::King as usize];
    if bb == 0 { None } else { Some(lsb_bit(bb)) }
  }

  /// Returns `true` if `color`'s king is currently in check.
  pub fn is_in_check(&self, color: Color) -> bool {
    match self.king_square(color) {
      Some(sq) => self.is_square_attacked(sq, color.flip()),
      None => false,
    }
  }
}

fn push_promotions(
  moves: &mut Vec<Move>,
  from: usize,
  to: usize,
  is_capture: bool,
) {
  let flags = if is_capture {
    [
      MoveFlag::PromoCaptureQueen,
      MoveFlag::PromoCaptureRook,
      MoveFlag::PromoCaptureBishop,
      MoveFlag::PromoCaptureKnight,
    ]
  } else {
    [
      MoveFlag::PromoQueen,
      MoveFlag::PromoRook,
      MoveFlag::PromoBishop,
      MoveFlag::PromoKnight,
    ]
  };

  for flag in flags {
    moves.push(Move::new(from, to, flag));
  }
}

impl Board {
  /// Generates all pseudo-legal moves for `self.side_to_move`.
  pub fn generate_pseudo_legal_moves(&self) -> Vec<Move> {
    let mut moves = Vec::with_capacity(64);
    let us = self.side_to_move;
    let them = us.flip();
    let us_ix = us as usize;
    let them_ix = them as usize;

    let us_occ = self.occupancies[us_ix];
    let them_occ = self.occupancies[them_ix];
    let all_occ = self.all_pieces();
    let empty = !all_occ;

    // 1. Pawns
    let mut pawns = self.pieces[us_ix][Piece::Pawn as usize];
    let (push_delta, dbl_delta, promo_rank, start_rank) = match us {
      Color::White => (8usize, 16usize, RANK_8, RANK_2),
      Color::Black => (8usize, 16usize, RANK_1, RANK_7),
    };

    while pawns != 0 {
      let from = pop_lsb(&mut pawns);
      let from_bb = 1u64 << from;

      // Single push
      let to_single = match us {
        Color::White => from + push_delta,
        Color::Black => from - push_delta,
      };
      if get_bit(empty, to_single) {
        if (1u64 << to_single) & promo_rank != 0 {
          push_promotions(&mut moves, from, to_single, false);
        } else {
          moves.push(Move::new(from, to_single, MoveFlag::Quiet));

          // Double push
          if (from_bb & start_rank) != 0 {
            let to_double = match us {
              Color::White => from + dbl_delta,
              Color::Black => from - dbl_delta,
            };
            if get_bit(empty, to_double) {
              moves.push(Move::new(from, to_double, MoveFlag::DoublePawnPush));
            }
          }
        }
      }

      // Captures (including promotions)
      let mut attacks = PAWN_ATTACKS[us_ix][from] & them_occ;
      while attacks != 0 {
        let to = pop_lsb(&mut attacks);
        if (1u64 << to) & promo_rank != 0 {
          push_promotions(&mut moves, from, to, true);
        } else {
          moves.push(Move::new(from, to, MoveFlag::Capture));
        }
      }

      // En passant
      if let Some(ep_sq) = self.en_passant
        && get_bit(PAWN_ATTACKS[us_ix][from], ep_sq)
      {
        moves.push(Move::new(from, ep_sq, MoveFlag::EnPassant));
      }
    }

    // 2. Knights
    let mut knights = self.pieces[us_ix][Piece::Knight as usize];
    while knights != 0 {
      let from = pop_lsb(&mut knights);
      let mut attacks = KNIGHT_ATTACKS[from] & !us_occ;
      while attacks != 0 {
        let to = pop_lsb(&mut attacks);
        let flag = if get_bit(them_occ, to) {
          MoveFlag::Capture
        } else {
          MoveFlag::Quiet
        };
        moves.push(Move::new(from, to, flag));
      }
    }

    // 3. Bishops
    let mut bishops = self.pieces[us_ix][Piece::Bishop as usize];
    while bishops != 0 {
      let from = pop_lsb(&mut bishops);
      let mut attacks = bishop_attacks(from, all_occ) & !us_occ;
      while attacks != 0 {
        let to = pop_lsb(&mut attacks);
        let flag = if get_bit(them_occ, to) {
          MoveFlag::Capture
        } else {
          MoveFlag::Quiet
        };
        moves.push(Move::new(from, to, flag));
      }
    }

    // 4. Rooks
    let mut rooks = self.pieces[us_ix][Piece::Rook as usize];
    while rooks != 0 {
      let from = pop_lsb(&mut rooks);
      let mut attacks = rook_attacks(from, all_occ) & !us_occ;
      while attacks != 0 {
        let to = pop_lsb(&mut attacks);
        let flag = if get_bit(them_occ, to) {
          MoveFlag::Capture
        } else {
          MoveFlag::Quiet
        };
        moves.push(Move::new(from, to, flag));
      }
    }

    // 5. Queens
    let mut queens = self.pieces[us_ix][Piece::Queen as usize];
    while queens != 0 {
      let from = pop_lsb(&mut queens);
      let mut attacks = queen_attacks(from, all_occ) & !us_occ;
      while attacks != 0 {
        let to = pop_lsb(&mut attacks);
        let flag = if get_bit(them_occ, to) {
          MoveFlag::Capture
        } else {
          MoveFlag::Quiet
        };
        moves.push(Move::new(from, to, flag));
      }
    }

    // 6. King
    if let Some(from) = self.king_square(us) {
      let mut attacks = KING_ATTACKS[from] & !us_occ;
      while attacks != 0 {
        let to = pop_lsb(&mut attacks);
        let flag = if get_bit(them_occ, to) {
          MoveFlag::Capture
        } else {
          MoveFlag::Quiet
        };
        moves.push(Move::new(from, to, flag));
      }

      // Castling (pseudo-legal path/occupancy/attack checks)
      match us {
        Color::White => {
          if (self.castling_rights & CASTLE_WK) != 0
            && from == E1
            && !get_bit(all_occ, F1)
            && !get_bit(all_occ, G1)
            && !self.is_square_attacked(E1, them)
            && !self.is_square_attacked(F1, them)
            && !self.is_square_attacked(G1, them)
          {
            moves.push(Move::new(E1, G1, MoveFlag::KingCastle));
          }
          if (self.castling_rights & CASTLE_WQ) != 0
            && from == E1
            && !get_bit(all_occ, D1)
            && !get_bit(all_occ, C1)
            && !get_bit(all_occ, B1)
            && !self.is_square_attacked(E1, them)
            && !self.is_square_attacked(D1, them)
            && !self.is_square_attacked(C1, them)
          {
            moves.push(Move::new(E1, C1, MoveFlag::QueenCastle));
          }
        },
        Color::Black => {
          if (self.castling_rights & CASTLE_BK) != 0
            && from == E8
            && !get_bit(all_occ, F8)
            && !get_bit(all_occ, G8)
            && !self.is_square_attacked(E8, them)
            && !self.is_square_attacked(F8, them)
            && !self.is_square_attacked(G8, them)
          {
            moves.push(Move::new(E8, G8, MoveFlag::KingCastle));
          }
          if (self.castling_rights & CASTLE_BQ) != 0
            && from == E8
            && !get_bit(all_occ, D8)
            && !get_bit(all_occ, C8)
            && !get_bit(all_occ, B8)
            && !self.is_square_attacked(E8, them)
            && !self.is_square_attacked(D8, them)
            && !self.is_square_attacked(C8, them)
          {
            moves.push(Move::new(E8, C8, MoveFlag::QueenCastle));
          }
        },
      }
    }

    moves
  }
}

const CASTLING_RIGHTS_MASK: [u8; 64] = {
  let mut mask = [0b1111u8; 64];
  mask[A1] &= !CASTLE_WQ;
  mask[E1] &= !(CASTLE_WK | CASTLE_WQ);
  mask[H1] &= !CASTLE_WK;
  mask[A8] &= !CASTLE_BQ;
  mask[E8] &= !(CASTLE_BK | CASTLE_BQ);
  mask[H8] &= !CASTLE_BK;
  mask
};

impl Board {
  fn find_piece_at(&self, color: Color, sq: usize) -> Option<Piece> {
    let c = color as usize;
    for p in 0..6 {
      if get_bit(self.pieces[c][p], sq) {
        return Some(match p {
          0 => Piece::Pawn,
          1 => Piece::Knight,
          2 => Piece::Bishop,
          3 => Piece::Rook,
          4 => Piece::Queen,
          5 => Piece::King,
          _ => unreachable!(),
        });
      }
    }
    None
  }

  pub fn generate_legal_moves(&self) -> Vec<Move> {
    self
      .generate_pseudo_legal_moves()
      .into_iter()
      .filter_map(|mv| self.make_move(mv).map(|_| mv))
      .collect()
  }
}

pub fn perft(board: &Board, depth: u32) -> u64 {
  if depth == 0 {
    return 1;
  }

  let pseudo = board.generate_pseudo_legal_moves();
  if depth == 1 {
    return pseudo
      .into_iter()
      .filter(|&mv| board.make_move(mv).is_some())
      .count() as u64;
  }

  let mut nodes = 0;
  for mv in pseudo {
    if let Some(next) = board.make_move(mv) {
      nodes += perft(&next, depth - 1);
    }
  }
  nodes
}

#[cfg(test)]
mod perft_tests {
  use super::*;

  #[test]
  fn test_startpos_perft() {
    let board = Board::start_pos();
    assert_eq!(perft(&board, 1), 20);
    assert_eq!(perft(&board, 2), 400);
    assert_eq!(perft(&board, 3), 8_902);
    assert_eq!(perft(&board, 4), 197_281);
  }

  #[test]
  fn test_kiwipete_perft_shallow() {
    let fen =
      "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
    let board = Board::from_fen(fen).expect("Valid Kiwipete FEN");
    assert_eq!(perft(&board, 1), 48);
    assert_eq!(perft(&board, 2), 2_039);
    assert_eq!(perft(&board, 3), 97_862);
  }
}

pub struct ZobristKeys {
  pub pieces:     [[[u64; 64]; 6]; 2],
  pub side:       u64,
  pub castling:   [u64; 16],
  pub en_passant: [u64; 64],
}

const fn next_rand(state: &mut u64) -> u64 {
  let mut x = *state;
  x ^= x << 13;
  x ^= x >> 7;
  x ^= x << 17;
  *state = x;
  x
}

const fn init_zobrist() -> ZobristKeys {
  let mut seed = 0x98F1_07AD_C245_3B19u64;
  let mut keys = ZobristKeys {
    pieces:     [[[0; 64]; 6]; 2],
    side:       0,
    castling:   [0; 16],
    en_passant: [0; 64],
  };

  let mut c = 0;
  while c < 2 {
    let mut p = 0;
    while p < 6 {
      let mut sq = 0;
      while sq < 64 {
        keys.pieces[c][p][sq] = next_rand(&mut seed);
        sq += 1;
      }
      p += 1;
    }
    c += 1;
  }

  keys.side = next_rand(&mut seed);

  let mut cr = 0;
  while cr < 16 {
    keys.castling[cr] = next_rand(&mut seed);
    cr += 1;
  }

  let mut sq = 0;
  while sq < 64 {
    keys.en_passant[sq] = next_rand(&mut seed);
    sq += 1;
  }

  keys
}

pub const ZOBRIST: ZobristKeys = init_zobrist();

impl Board {
  /// Computes the full Zobrist hash from scratch (used in `start_pos` and
  /// `from_fen`).
  pub fn compute_hash(&self) -> u64 {
    let mut h = 0u64;

    for c in 0..2 {
      for p in 0..6 {
        let mut bb = self.pieces[c][p];
        while bb != 0 {
          let sq = pop_lsb(&mut bb);
          h ^= ZOBRIST.pieces[c][p][sq];
        }
      }
    }

    if self.side_to_move == Color::Black {
      h ^= ZOBRIST.side;
    }

    h ^= ZOBRIST.castling[(self.castling_rights & 0x0F) as usize];

    if let Some(ep) = self.en_passant {
      h ^= ZOBRIST.en_passant[ep];
    }

    h
  }
}

impl Board {
  /// Applies `mv` to a copy of the board, updating piece bitboards, flags, and
  /// Zobrist hash. Returns `None` if the move is illegal (leaves
  /// `self.side_to_move`'s king in check).
  pub fn make_move(&self, mv: Move) -> Option<Board> {
    let mut next = *self;
    let us = self.side_to_move;
    let them = us.flip();
    let us_ix = us as usize;
    let them_ix = them as usize;

    let from = mv.from();
    let to = mv.to();
    let flag = mv.flag_bits();

    let moved_piece = self.find_piece_at(us, from)?;

    // 1. XOR out old en passant square and old castling rights
    if let Some(ep) = self.en_passant {
      next.hash ^= ZOBRIST.en_passant[ep];
    }
    next.hash ^= ZOBRIST.castling[(self.castling_rights & 0x0F) as usize];

    // 2. Remove moving piece from origin (bitboard + hash)
    next.pieces[us_ix][moved_piece as usize] =
      clear_bit(next.pieces[us_ix][moved_piece as usize], from);
    next.hash ^= ZOBRIST.pieces[us_ix][moved_piece as usize][from];

    // 3. Handle captures (bitboard + hash)
    let mut is_pawn_or_capture = moved_piece == Piece::Pawn;
    if flag == MoveFlag::EnPassant as u16 {
      is_pawn_or_capture = true;
      let cap_sq = match us {
        Color::White => to - 8,
        Color::Black => to + 8,
      };
      next.pieces[them_ix][Piece::Pawn as usize] =
        clear_bit(next.pieces[them_ix][Piece::Pawn as usize], cap_sq);
      next.hash ^= ZOBRIST.pieces[them_ix][Piece::Pawn as usize][cap_sq];
    } else if mv.is_capture() {
      is_pawn_or_capture = true;
      if let Some(captured) = self.find_piece_at(them, to) {
        next.pieces[them_ix][captured as usize] =
          clear_bit(next.pieces[them_ix][captured as usize], to);
        next.hash ^= ZOBRIST.pieces[them_ix][captured as usize][to];
      }
    }

    // 4. Place moved or promoted piece on destination (bitboard + hash)
    let placed_piece = if mv.is_promotion() {
      mv.promotion_piece()?
    } else {
      moved_piece
    };
    next.pieces[us_ix][placed_piece as usize] =
      set_bit(next.pieces[us_ix][placed_piece as usize], to);
    next.hash ^= ZOBRIST.pieces[us_ix][placed_piece as usize][to];

    // 5. Move rook on castling (bitboard + hash)
    if flag == MoveFlag::KingCastle as u16 {
      let (r_from, r_to) = match us {
        Color::White => (H1, F1),
        Color::Black => (H8, F8),
      };
      next.pieces[us_ix][Piece::Rook as usize] =
        clear_bit(next.pieces[us_ix][Piece::Rook as usize], r_from);
      next.pieces[us_ix][Piece::Rook as usize] =
        set_bit(next.pieces[us_ix][Piece::Rook as usize], r_to);
      next.hash ^= ZOBRIST.pieces[us_ix][Piece::Rook as usize][r_from];
      next.hash ^= ZOBRIST.pieces[us_ix][Piece::Rook as usize][r_to];
    } else if flag == MoveFlag::QueenCastle as u16 {
      let (r_from, r_to) = match us {
        Color::White => (A1, D1),
        Color::Black => (A8, D8),
      };
      next.pieces[us_ix][Piece::Rook as usize] =
        clear_bit(next.pieces[us_ix][Piece::Rook as usize], r_from);
      next.pieces[us_ix][Piece::Rook as usize] =
        set_bit(next.pieces[us_ix][Piece::Rook as usize], r_to);
      next.hash ^= ZOBRIST.pieces[us_ix][Piece::Rook as usize][r_from];
      next.hash ^= ZOBRIST.pieces[us_ix][Piece::Rook as usize][r_to];
    }

    // 6. Update castling rights and XOR in new castling hash
    next.castling_rights &=
      CASTLING_RIGHTS_MASK[from] & CASTLING_RIGHTS_MASK[to];
    next.hash ^= ZOBRIST.castling[(next.castling_rights & 0x0F) as usize];

    // 7. Update en passant target and XOR in new en passant hash
    next.en_passant = if flag == MoveFlag::DoublePawnPush as u16 {
      let ep_sq = match us {
        Color::White => from + 8,
        Color::Black => from - 8,
      };
      next.hash ^= ZOBRIST.en_passant[ep_sq];
      Some(ep_sq)
    } else {
      None
    };

    // 8. Update clocks, flip side to move, and XOR side hash
    if is_pawn_or_capture {
      next.halfmove_clock = 0;
    } else {
      next.halfmove_clock = next.halfmove_clock.saturating_add(1);
    }
    if us == Color::Black {
      next.fullmove_number = next.fullmove_number.saturating_add(1);
    }
    next.side_to_move = them;
    next.hash ^= ZOBRIST.side;

    next.update_occupancies();

    // 9. Reject move if our king is left in check
    if next.is_in_check(us) {
      return None;
    }

    Some(next)
  }
}

pub fn square_to_uci(sq: usize) -> String {
  let file = (b'a' + (sq % 8) as u8) as char;
  let rank = (b'1' + (sq / 8) as u8) as char;
  format!("{}{}", file, rank)
}

impl Move {
  pub fn to_uci(self) -> String {
    let mut s = format!(
      "{}{}",
      square_to_uci(self.from()),
      square_to_uci(self.to())
    );
    if self.is_promotion() {
      let promo_ch = match self.promotion_piece() {
        Some(Piece::Queen) => 'q',
        Some(Piece::Rook) => 'r',
        Some(Piece::Bishop) => 'b',
        Some(Piece::Knight) => 'n',
        _ => ' ',
      };
      s.push(promo_ch);
    }
    s
  }
}

/// Prints node counts per root move and returns the total node count at
/// `depth`.
pub fn perft_divide(board: &Board, depth: u32) -> u64 {
  let mut total = 0;
  for mv in board.generate_legal_moves() {
    if let Some(next) = board.make_move(mv) {
      let nodes = if depth <= 1 {
        1
      } else {
        perft(&next, depth - 1)
      };
      println!("{}: {}", mv.to_uci(), nodes);
      total += nodes;
    }
  }
  println!("\nNodes searched: {}", total);
  total
}

const PIECE_VALUES: [i32; 6] = [100, 320, 330, 500, 900, 20_000];

// Piece-Square Tables from White's perspective (flipped vertically for Black)
const PAWN_PST: [i32; 64] = [
  0, 0, 0, 0, 0, 0, 0, 0, 5, 10, 10, -20, -20, 10, 10, 5, 5, -5, -10, 0, 0,
  -10, -5, 5, 0, 0, 0, 20, 20, 0, 0, 0, 5, 5, 10, 25, 25, 10, 5, 5, 10, 10, 20,
  30, 30, 20, 10, 10, 50, 50, 50, 50, 50, 50, 50, 50, 0, 0, 0, 0, 0, 0, 0, 0,
];

const KNIGHT_PST: [i32; 64] = [
  -50, -40, -30, -30, -30, -30, -40, -50, -40, -20, 0, 5, 5, 0, -20, -40, -30,
  5, 10, 15, 15, 10, 5, -30, -30, 0, 15, 20, 20, 15, 0, -30, -30, 5, 15, 20,
  20, 15, 5, -30, -30, 0, 10, 15, 15, 10, 0, -30, -40, -20, 0, 0, 0, 0, -20,
  -40, -50, -40, -30, -30, -30, -30, -40, -50,
];

const PHASE_WEIGHTS: [i32; 6] = [0, 1, 1, 2, 4, 0];
const MAX_PHASE: i32 = 24;

const MG_PIECE_VALUES: [i32; 6] = [82, 337, 365, 477, 1025, 20_000];
const EG_PIECE_VALUES: [i32; 6] = [94, 281, 297, 512, 936, 20_000];

const MG_PAWN_PST: [i32; 64] = [
  0, 0, 0, 0, 0, 0, 0, 0, -35, -1, -20, -23, -15, 24, 38, -22, -26, -4, -4,
  -10, 3, 3, 33, -12, -27, -2, -5, 12, 17, 6, 10, -25, -14, 13, 6, 21, 23, 12,
  17, -23, -6, 7, 26, 31, 65, 56, 25, -20, 98, 134, 61, 95, 68, 126, 34, -11,
  0, 0, 0, 0, 0, 0, 0, 0,
];

const EG_PAWN_PST: [i32; 64] = [
  0, 0, 0, 0, 0, 0, 0, 0, 13, 8, 8, 10, 13, 0, 2, -7, 4, 7, -6, 1, 0, -5, -1,
  -8, 13, 9, -3, -7, -7, -8, 3, -1, 32, 24, 13, 5, -2, 4, 17, 17, 94, 100, 85,
  67, 56, 53, 82, 84, 178, 173, 158, 134, 147, 132, 165, 187, 0, 0, 0, 0, 0, 0,
  0, 0,
];

const MG_KNIGHT_PST: [i32; 64] = [
  -105, -21, -58, -33, -17, -28, -19, -23, -29, -53, -12, -3, -1, 18, -14, -19,
  -23, -9, 12, 10, 19, 17, 25, -16, -13, 4, 16, 13, 28, 19, 21, -8, -9, 17, 19,
  53, 37, 69, 18, 22, -47, 60, 37, 65, 84, 129, 73, 44, -73, -41, 72, 36, 23,
  62, 7, -17, -167, -89, -34, -49, 61, -97, -15, -107,
];

const EG_KNIGHT_PST: [i32; 64] = [
  -29, -51, -23, -15, -22, -18, -50, -64, -42, -20, -10, -5, -2, -20, -23, -44,
  -23, -3, -1, 15, 10, -3, -20, -22, -18, -6, 16, 25, 16, 17, 4, -18, -17, 3,
  22, 22, 22, 11, 8, -18, -24, -20, 10, 9, -1, -9, -19, -41, -25, -8, -25, -2,
  -9, -25, -24, -52, -58, -38, -13, -28, -31, -27, -63, -99,
];

const MG_BISHOP_PST: [i32; 64] = [
  -33, -3, -14, -21, -13, -12, -39, -21, 4, 15, 16, 0, 7, 21, 33, 1, 0, 15, 15,
  15, 14, 27, 18, 10, -6, 13, 13, 26, 34, 12, 10, 4, -4, 5, 19, 50, 37, 37, 7,
  -2, -16, 37, 43, 40, 35, 50, 37, -2, -26, 16, -18, -13, 30, 59, 18, -47, -29,
  4, -82, -37, -25, -42, 7, -8,
];

const EG_BISHOP_PST: [i32; 64] = [
  -23, -9, -23, -5, -9, -16, -5, -17, -14, -18, -7, -1, 4, -9, -15, -27, -12,
  -3, 8, 10, 13, 3, -7, -15, -6, 3, 13, 19, 7, 10, -3, -9, -3, 9, 12, 9, 14,
  10, 3, 2, 2, -8, 0, -1, -2, 6, 0, 4, -8, -4, 7, -12, -3, -13, -4, -14, -14,
  -21, -11, -8, -7, -9, -17, -24,
];

const MG_ROOK_PST: [i32; 64] = [
  -19, -13, 1, 17, 16, 7, -37, -26, -44, -16, -20, -9, -1, 11, -6, -71, -45,
  -25, -16, -17, 3, 0, -5, -33, -36, -26, -12, -1, 9, -7, 6, -23, -24, -11, 7,
  26, 24, 35, -8, -20, -5, 19, 26, 36, 17, 45, 61, 16, 27, 32, 58, 62, 80, 67,
  26, 44, 32, 42, 32, 51, 63, 9, 31, 43,
];

const EG_ROOK_PST: [i32; 64] = [
  -9, 2, 3, -1, -5, -13, 4, -20, -6, -6, 0, 2, -9, -9, -11, -3, -4, 0, -5, -1,
  -7, -12, -8, -16, 3, 5, 8, 4, -5, -6, -8, -11, 4, 3, 13, 1, 2, 1, -1, 2, 7,
  7, 7, 5, 4, -3, -5, -3, 11, 13, 13, 11, -3, 3, 8, 3, 13, 10, 18, 15, 12, 12,
  8, 5,
];

const MG_QUEEN_PST: [i32; 64] = [
  -1, -18, -9, 10, -15, -25, -31, -50, -35, -8, 11, 2, 8, 15, -3, 1, -14, 2,
  -11, -2, -5, 2, 14, 5, -9, -26, -9, -10, -2, -4, 3, -3, -27, -27, -16, -16,
  -1, 17, -2, 1, -13, -17, 7, 8, 29, 56, 47, 57, -24, -39, -5, 1, -16, 57, 28,
  54, -28, 0, 29, 12, 59, 44, 43, 45,
];

const EG_QUEEN_PST: [i32; 64] = [
  -33, -28, -22, -43, -5, -32, -20, -41, -22, -23, -30, -16, -16, -23, -36,
  -32, -16, -27, 15, 6, 9, 17, 10, 5, -18, 28, 19, 47, 31, 34, 39, 23, 3, 22,
  24, 45, 57, 40, 57, 36, -20, 6, 9, 49, 47, 35, 19, 9, -17, 20, 32, 41, 58,
  25, 30, 0, -9, 22, 22, 27, 27, 19, 10, 20,
];

// King stays tucked on the wings in MG, then centralizes aggressively in EG
const MG_KING_PST: [i32; 64] = [
  -15, 36, 12, -54, 8, -28, 24, 14, 1, 7, -8, -64, -43, -16, 9, 8, -14, -14,
  -22, -46, -44, -30, -15, -27, -49, -1, -27, -39, -46, -44, -33, -51, -17,
  -20, -12, -27, -30, -25, -14, -36, -9, 24, 2, -16, -20, 6, 22, -22, 29, -1,
  -20, -7, -8, -4, -38, -29, -65, 23, 16, -15, -56, -34, 2, 13,
];

const EG_KING_PST: [i32; 64] = [
  -53, -34, -21, -11, -28, -14, -24, -43, -27, -11, 4, 13, 14, 4, -5, -17, -19,
  -3, 11, 21, 23, 16, 7, -9, -18, -4, 21, 24, 27, 23, 9, -11, -8, 22, 24, 27,
  26, 33, 26, 3, 10, 17, 23, 15, 20, 45, 44, 13, -12, 17, 14, 17, 17, 38, 23,
  11, -74, -35, -18, -18, -11, 15, 4, -17,
];

#[inline(always)]
const fn mg_pst(piece_ix: usize, sq: usize) -> i32 {
  match piece_ix {
    0 => MG_PAWN_PST[sq],
    1 => MG_KNIGHT_PST[sq],
    2 => MG_BISHOP_PST[sq],
    3 => MG_ROOK_PST[sq],
    4 => MG_QUEEN_PST[sq],
    5 => MG_KING_PST[sq],
    _ => 0,
  }
}

#[inline(always)]
const fn eg_pst(piece_ix: usize, sq: usize) -> i32 {
  match piece_ix {
    0 => EG_PAWN_PST[sq],
    1 => EG_KNIGHT_PST[sq],
    2 => EG_BISHOP_PST[sq],
    3 => EG_ROOK_PST[sq],
    4 => EG_QUEEN_PST[sq],
    5 => EG_KING_PST[sq],
    _ => 0,
  }
}

const FILES: [Bitboard; 8] = [
  FILE_A, FILE_B, FILE_C, FILE_D, FILE_E, FILE_F, FILE_G, FILE_H,
];

const fn generate_passed_pawn_masks() -> [[Bitboard; 64]; 2] {
  let mut masks = [[0; 64]; 2];
  let mut sq = 0;

  while sq < 64 {
    let rank = sq / 8;
    let file = sq % 8;

    // Adjacent files + own file
    let mut file_span = FILES[file];
    if file > 0 {
      file_span |= FILES[file - 1];
    }
    if file < 7 {
      file_span |= FILES[file + 1];
    }

    // White: all ranks strictly ahead (`r > rank`)
    let mut w_ranks = 0u64;
    let mut r = rank + 1;
    while r < 8 {
      w_ranks |= RANK_1 << (r * 8);
      r += 1;
    }
    masks[Color::White as usize][sq] = file_span & w_ranks;

    // Black: all ranks strictly ahead (`r < rank`)
    let mut b_ranks = 0u64;
    let mut r = 0;
    while r < rank {
      b_ranks |= RANK_1 << (r * 8);
      r += 1;
    }
    masks[Color::Black as usize][sq] = file_span & b_ranks;

    sq += 1;
  }

  masks
}

pub const PASSED_PAWN_MASKS: [[Bitboard; 64]; 2] = generate_passed_pawn_masks();

// Passed pawn bonuses indexed by relative rank (0..=7, where rank 6 is one step
// from promotion)
const PASSED_PAWN_MG: [i32; 8] = [0, 5, 10, 20, 35, 60, 100, 0];
const PASSED_PAWN_EG: [i32; 8] = [0, 10, 20, 40, 70, 120, 200, 0];

const BISHOP_PAIR_MG: i32 = 30;
const BISHOP_PAIR_EG: i32 = 50;
const ROOK_OPEN_FILE_MG: i32 = 20;
const ROOK_SEMI_OPEN_FILE_MG: i32 = 10;

impl Board {
  /// Evaluates middlegame king safety for `color` (pawn shield, open files,
  /// enemy zone attacks).
  fn evaluate_king_safety(&self, color: Color) -> i32 {
    let Some(king_sq) = self.king_square(color) else {
      return 0;
    };

    let us = color as usize;
    let them = color.flip() as usize;
    let our_pawns = self.pieces[us][Piece::Pawn as usize];
    let their_pawns = self.pieces[them][Piece::Pawn as usize];
    let all_pawns = our_pawns | their_pawns;

    let king_file = king_sq % 8;
    let king_rank = king_sq / 8;
    let mut safety = 0;

    let min_file = king_file.saturating_sub(1);
    let max_file = (king_file + 1).min(7);

    for f in min_file..=max_file {
      let file_mask = FILES[f];

      // Open / semi-open file penalties near the king
      if (all_pawns & file_mask) == 0 {
        safety -= 25;
      } else if (our_pawns & file_mask) == 0 {
        safety -= 15;
      }

      // Pawn shield directly in front of the king (1 or 2 ranks ahead)
      let shield_mask = match color {
        Color::White if king_rank <= 2 => {
          file_mask
            & ((RANK_1 << ((king_rank + 1) * 8))
              | (RANK_1 << ((king_rank + 2) * 8)))
        },
        Color::Black if king_rank >= 5 => {
          file_mask
            & ((RANK_1 << ((king_rank - 1) * 8))
              | (RANK_1 << ((king_rank - 2) * 8)))
        },
        _ => 0,
      };

      if (our_pawns & shield_mask) != 0 {
        safety += 12;
      }
    }

    // Count enemy non-pawn pieces attacking the 8-square king zone
    let king_zone = KING_ATTACKS[king_sq];
    let occ = self.all_pieces();
    let mut enemy_attackers = 0;

    let mut knights = self.pieces[them][Piece::Knight as usize];
    while knights != 0 {
      if (KNIGHT_ATTACKS[pop_lsb(&mut knights)] & king_zone) != 0 {
        enemy_attackers += 2;
      }
    }
    let mut bishops = self.pieces[them][Piece::Bishop as usize];
    while bishops != 0 {
      if (bishop_attacks(pop_lsb(&mut bishops), occ) & king_zone) != 0 {
        enemy_attackers += 2;
      }
    }
    let mut rooks = self.pieces[them][Piece::Rook as usize];
    while rooks != 0 {
      if (rook_attacks(pop_lsb(&mut rooks), occ) & king_zone) != 0 {
        enemy_attackers += 3;
      }
    }
    let mut queens = self.pieces[them][Piece::Queen as usize];
    while queens != 0 {
      if (queen_attacks(pop_lsb(&mut queens), occ) & king_zone) != 0 {
        enemy_attackers += 5;
      }
    }

    // Quadratic scaling: 1 attacker is mild, 3+ attackers is a serious mating
    // attack
    safety -= enemy_attackers * enemy_attackers;
    safety
  }

  /// Tapered static evaluation in centipawns from the perspective of
  /// `self.side_to_move`.
  pub fn evaluate(&self) -> i32 {
    let mut mg_score = 0;
    let mut eg_score = 0;
    let mut phase = 0;

    let w_pawns = self.pieces[Color::White as usize][Piece::Pawn as usize];
    let b_pawns = self.pieces[Color::Black as usize][Piece::Pawn as usize];
    let all_pawns = w_pawns | b_pawns;

    // 1. Material + Piece-Square Tables + Game Phase accumulation
    for p in 0..6 {
      let mut w_bb = self.pieces[Color::White as usize][p];
      while w_bb != 0 {
        let sq = pop_lsb(&mut w_bb);
        mg_score += MG_PIECE_VALUES[p] + mg_pst(p, sq);
        eg_score += EG_PIECE_VALUES[p] + eg_pst(p, sq);
        phase += PHASE_WEIGHTS[p];
      }

      let mut b_bb = self.pieces[Color::Black as usize][p];
      while b_bb != 0 {
        let sq = pop_lsb(&mut b_bb);
        let mirrored = sq ^ 56;
        mg_score -= MG_PIECE_VALUES[p] + mg_pst(p, mirrored);
        eg_score -= EG_PIECE_VALUES[p] + eg_pst(p, mirrored);
        phase += PHASE_WEIGHTS[p];
      }
    }

    // 2. Passed Pawns
    let mut wp = w_pawns;
    while wp != 0 {
      let sq = pop_lsb(&mut wp);
      if (PASSED_PAWN_MASKS[Color::White as usize][sq] & b_pawns) == 0 {
        let rel_rank = sq / 8;
        mg_score += PASSED_PAWN_MG[rel_rank];
        eg_score += PASSED_PAWN_EG[rel_rank];
      }
    }

    let mut bp = b_pawns;
    while bp != 0 {
      let sq = pop_lsb(&mut bp);
      if (PASSED_PAWN_MASKS[Color::Black as usize][sq] & w_pawns) == 0 {
        let rel_rank = 7 - (sq / 8);
        mg_score -= PASSED_PAWN_MG[rel_rank];
        eg_score -= PASSED_PAWN_EG[rel_rank];
      }
    }

    // 3. Bishop Pair Bonus
    if self.pieces[Color::White as usize][Piece::Bishop as usize].count_ones()
      >= 2
    {
      mg_score += BISHOP_PAIR_MG;
      eg_score += BISHOP_PAIR_EG;
    }
    if self.pieces[Color::Black as usize][Piece::Bishop as usize].count_ones()
      >= 2
    {
      mg_score -= BISHOP_PAIR_MG;
      eg_score -= BISHOP_PAIR_EG;
    }

    // 4. Rook Open & Semi-Open File Bonuses
    let mut wr = self.pieces[Color::White as usize][Piece::Rook as usize];
    while wr != 0 {
      let file_mask = FILES[pop_lsb(&mut wr) % 8];
      if (all_pawns & file_mask) == 0 {
        mg_score += ROOK_OPEN_FILE_MG;
      } else if (w_pawns & file_mask) == 0 {
        mg_score += ROOK_SEMI_OPEN_FILE_MG;
      }
    }

    let mut br = self.pieces[Color::Black as usize][Piece::Rook as usize];
    while br != 0 {
      let file_mask = FILES[pop_lsb(&mut br) % 8];
      if (all_pawns & file_mask) == 0 {
        mg_score -= ROOK_OPEN_FILE_MG;
      } else if (b_pawns & file_mask) == 0 {
        mg_score -= ROOK_SEMI_OPEN_FILE_MG;
      }
    }

    // 5. Middlegame King Safety
    mg_score += self.evaluate_king_safety(Color::White);
    mg_score -= self.evaluate_king_safety(Color::Black);

    // 6. Linear Tapered Interpolation between Middlegame and Endgame
    let clamped_phase = phase.min(MAX_PHASE);
    let tapered = (mg_score * clamped_phase
      + eg_score * (MAX_PHASE - clamped_phase))
      / MAX_PHASE;

    match self.side_to_move {
      Color::White => tapered,
      Color::Black => -tapered,
    }
  }
}

impl Board {
  /// Scores moves so alpha-beta examines captures and promotions first.
  fn score_move(&self, mv: Move) -> i32 {
    let mut score = 0;
    let us = self.side_to_move;
    let them = us.flip();

    if mv.is_capture() {
      let attacker =
        self.find_piece_at(us, mv.from()).unwrap_or(Piece::Pawn) as usize;
      let victim = if mv.flag_bits() == MoveFlag::EnPassant as u16 {
        Piece::Pawn as usize
      } else {
        self.find_piece_at(them, mv.to()).unwrap_or(Piece::Pawn) as usize
      };
      // MVV-LVA: prioritize high-value victim captured by low-value attacker
      score += 10_000 + PIECE_VALUES[victim] * 10 - PIECE_VALUES[attacker];
    }

    if let Some(promo) = mv.promotion_piece()
      && mv.is_promotion()
    {
      score += 8_000 + PIECE_VALUES[promo as usize];
    }

    score
  }
}

#[inline(always)]
const fn pst_bonus(piece_ix: usize, sq: usize) -> i32 {
  match piece_ix {
    0 => PAWN_PST[sq],
    1 => KNIGHT_PST[sq],
    _ => 0,
  }
}

#[cfg(test)]
mod tapered_eval_tests {
  use super::*;

  #[test]
  fn test_symmetry_and_positional_bonuses() {
    init_magic_bitboards();

    // 1. Starting position must be strictly 0 (symmetric tables & king safety)
    let start = Board::start_pos();
    assert_eq!(start.evaluate(), 0);

    // 2. Passed pawn on 6th rank should score higher than a blocked non-passed
    //    pawn
    let passed = Board::from_fen("4k3/8/4P3/8/8/8/8/4K3 w - - 0 1").unwrap();
    let blocked = Board::from_fen("4k3/4p3/4P3/8/8/8/8/4K3 w - - 0 1").unwrap();
    assert!(
      passed.evaluate() > blocked.evaluate() + 150,
      "Passed pawn should receive substantial endgame bonus"
    );

    // 3. King centralization in endgame vs cornering
    let centralized_king =
      Board::from_fen("7k/8/8/4K3/8/8/8/8 w - - 0 1").unwrap();
    let cornered_king = Board::from_fen("7k/8/8/8/8/8/8/K7 w - - 0 1").unwrap();
    assert!(
      centralized_king.evaluate() > cornered_king.evaluate(),
      "Endgame king should prefer center over corner"
    );

    // 4. Intact pawn shield in middlegame vs exposed king
    let shielded = Board::from_fen(
      "r1bq1rk1/pppp1ppp/2n2n2/4p3/4P3/2N2N2/PPPP1PPP/R1BQ1RK1 w - - 0 1",
    )
    .unwrap();
    let exposed = Board::from_fen(
      "r1bq1rk1/pppp1ppp/2n2n2/4p3/4P3/2N2N2/PPPP3P/R1BQ1RK1 w - - 0 1",
    )
    .unwrap();
    assert!(
      shielded.evaluate() > exposed.evaluate(),
      "Intact king pawn shield should score higher in middlegame"
    );
  }
}

const INF: i32 = 100_000;
const MATE_SCORE: i32 = 90_000;

#[cfg(test)]
mod zobrist_tests {
  use super::*;

  #[test]
  fn test_incremental_zobrist_consistency() {
    let fen =
      "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
    let mut board = Board::from_fen(fen).unwrap();
    board.hash = board.compute_hash();

    for mv in board.generate_legal_moves() {
      let next = board.make_move(mv).unwrap();
      assert_eq!(
        next.hash,
        next.compute_hash(),
        "Zobrist hash mismatch after move {}",
        mv.to_uci()
      );
    }
  }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TTFlag {
  Exact,
  Alpha, // Upper bound (failed low)
  Beta,  // Lower bound (failed high)
}

#[derive(Copy, Clone, Debug)]
pub struct TTEntry {
  pub key:       u64,
  pub depth:     u32,
  pub score:     i32,
  pub flag:      TTFlag,
  pub best_move: Option<Move>,
}

pub struct TranspositionTable {
  entries: Vec<Option<TTEntry>>,
  mask:    usize,
}

impl TranspositionTable {
  /// Creates a table with power-of-two entries (e.g., 1 << 20 = ~1M entries,
  /// ~32 MB).
  pub fn new(size_pow2: usize) -> Self {
    let len = 1usize << size_pow2;
    Self {
      entries: vec![None; len],
      mask:    len - 1,
    }
  }

  #[inline(always)]
  pub fn probe(&self, key: u64) -> Option<TTEntry> {
    let entry = self.entries[(key as usize) & self.mask]?;
    if entry.key == key { Some(entry) } else { None }
  }

  #[inline(always)]
  pub fn store(&mut self, entry: TTEntry) {
    let idx = (entry.key as usize) & self.mask;
    // Replace if empty, different position, or new search is at least as deep
    let should_replace = match self.entries[idx] {
      None => true,
      Some(existing) => {
        existing.key != entry.key || entry.depth >= existing.depth
      },
    };
    if should_replace {
      self.entries[idx] = Some(entry);
    }
  }
}

impl TranspositionTable {
  /// Walks the Transposition Table starting from `root` to extract the
  /// Principal Variation. Validates move legality and stops on hash
  /// collisions, missing entries, or repetitions.
  pub fn extract_pv(&self, root: &Board, max_len: usize) -> Vec<Move> {
    let mut pv = Vec::with_capacity(max_len);
    let mut current = *root;
    let mut seen_hashes = Vec::with_capacity(max_len);

    while pv.len() < max_len {
      if seen_hashes.contains(&current.hash) {
        break;
      }
      seen_hashes.push(current.hash);

      let Some(entry) = self.probe(current.hash) else {
        break;
      };
      let Some(mv) = entry.best_move else {
        break;
      };

      // Verify the TT move is genuinely legal on `current` (guards against
      // 64-bit hash collisions)
      if !current.generate_legal_moves().contains(&mv) {
        break;
      }

      let Some(next) = current.make_move(mv) else {
        break;
      };

      pv.push(mv);
      current = next;
    }

    pv
  }

  /// Formats the extracted PV moves as a space-separated UCI string (e.g.,
  /// "e1e8 f8e8 e2e8").
  pub fn format_pv(&self, root: &Board, max_len: usize) -> String {
    self
      .extract_pv(root, max_len)
      .into_iter()
      .map(|mv| mv.to_uci())
      .collect::<Vec<_>>()
      .join(" ")
  }
}

use std::io::{self, BufRead, Write};

/// Parses a UCI move string (e.g., "e2e4", "e7e8q") against legal moves on
/// `board`.
pub fn parse_uci_move(board: &Board, uci_str: &str) -> Option<Move> {
  board
    .generate_legal_moves()
    .into_iter()
    .find(|mv| mv.to_uci() == uci_str)
}

/// Handles the UCI `position` command.
fn handle_position(tokens: &[&str], state: &mut SearchState) -> Board {
  state.rep_stack.clear();

  let mut board = Board::start_pos();
  board.hash = board.compute_hash();
  let mut idx = 1;

  if tokens.get(idx) == Some(&"startpos") {
    idx += 1;
  } else if tokens.get(idx) == Some(&"fen") {
    idx += 1;
    let mut fen_parts = Vec::new();
    while idx < tokens.len() && tokens[idx] != "moves" {
      fen_parts.push(tokens[idx]);
      idx += 1;
    }
    if let Ok(mut parsed) = Board::from_fen(&fen_parts.join(" ")) {
      parsed.hash = parsed.compute_hash();
      board = parsed;
    }
  }

  // Push the initial position hash
  state.rep_stack.push(board.hash);

  if tokens.get(idx) == Some(&"moves") {
    idx += 1;
    while idx < tokens.len() {
      if let Some(mv) = parse_uci_move(&board, tokens[idx])
        && let Some(next) = board.make_move(mv)
      {
        board = next;
        state.rep_stack.push(board.hash);
      }
      idx += 1;
    }
  }

  board
}

use std::sync::OnceLock;

struct MagicEntry {
  mask:   Bitboard,
  magic:  u64,
  shift:  u32,
  offset: usize,
}

struct MagicTables {
  rook_entries:   [MagicEntry; 64],
  bishop_entries: [MagicEntry; 64],
  rook_attacks:   Vec<Bitboard>,
  bishop_attacks: Vec<Bitboard>,
}

static MAGIC_TABLES: OnceLock<MagicTables> = OnceLock::new();

/// Computes relevant occupancy mask for a rook on `sq` (excludes outer board
/// edges).
const fn rook_relevant_mask(sq: usize) -> Bitboard {
  let mut mask = 0;
  let rank = sq / 8;
  let file = sq % 8;

  let mut r = rank + 1;
  while r <= 6 {
    mask |= 1u64 << (r * 8 + file);
    r += 1;
  }
  let mut r = rank as isize - 1;
  while r >= 1 {
    mask |= 1u64 << ((r as usize) * 8 + file);
    r -= 1;
  }
  let mut f = file + 1;
  while f <= 6 {
    mask |= 1u64 << (rank * 8 + f);
    f += 1;
  }
  let mut f = file as isize - 1;
  while f >= 1 {
    mask |= 1u64 << (rank * 8 + (f as usize));
    f -= 1;
  }
  mask
}

/// Computes relevant occupancy mask for a bishop on `sq` (excludes outer board
/// edges).
const fn bishop_relevant_mask(sq: usize) -> Bitboard {
  let mut mask = 0;
  let rank = (sq / 8) as isize;
  let file = (sq % 8) as isize;

  let (mut r, mut f) = (rank + 1, file + 1);
  while r <= 6 && f <= 6 {
    mask |= 1u64 << ((r as usize) * 8 + (f as usize));
    r += 1;
    f += 1;
  }
  (r, f) = (rank + 1, file - 1);
  while r <= 6 && f >= 1 {
    mask |= 1u64 << ((r as usize) * 8 + (f as usize));
    r += 1;
    f -= 1;
  }
  (r, f) = (rank - 1, file + 1);
  while r >= 1 && f <= 6 {
    mask |= 1u64 << ((r as usize) * 8 + (f as usize));
    r -= 1;
    f += 1;
  }
  (r, f) = (rank - 1, file - 1);
  while r >= 1 && f >= 1 {
    mask |= 1u64 << ((r as usize) * 8 + (f as usize));
    r -= 1;
    f -= 1;
  }
  mask
}

/// Maps a subset index `idx` (0 .. 1 << bits) onto the set bits of `mask`.
const fn set_occupancy(idx: usize, bits: u32, mut mask: Bitboard) -> Bitboard {
  let mut occ = 0;
  let mut i = 0;
  while i < bits {
    let sq = pop_lsb(&mut mask);
    if (idx & (1 << i)) != 0 {
      occ |= 1u64 << sq;
    }
    i += 1;
  }
  occ
}

/// Classical ray attacks used strictly to populate the Magic Bitboard lookup
/// tables.
const fn rook_attacks_on_the_fly(sq: usize, occupancy: Bitboard) -> Bitboard {
  let mut attacks = 0;
  let rank = (sq / 8) as isize;
  let file = (sq % 8) as isize;

  let mut r = rank + 1;
  while r <= 7 {
    let t = (r as usize) * 8 + (file as usize);
    attacks |= 1u64 << t;
    if (occupancy & (1u64 << t)) != 0 {
      break;
    }
    r += 1;
  }
  r = rank - 1;
  while r >= 0 {
    let t = (r as usize) * 8 + (file as usize);
    attacks |= 1u64 << t;
    if (occupancy & (1u64 << t)) != 0 {
      break;
    }
    r -= 1;
  }
  let mut f = file + 1;
  while f <= 7 {
    let t = (rank as usize) * 8 + (f as usize);
    attacks |= 1u64 << t;
    if (occupancy & (1u64 << t)) != 0 {
      break;
    }
    f += 1;
  }
  f = file - 1;
  while f >= 0 {
    let t = (rank as usize) * 8 + (f as usize);
    attacks |= 1u64 << t;
    if (occupancy & (1u64 << t)) != 0 {
      break;
    }
    f -= 1;
  }
  attacks
}

const fn bishop_attacks_on_the_fly(sq: usize, occupancy: Bitboard) -> Bitboard {
  let mut attacks = 0;
  let rank = (sq / 8) as isize;
  let file = (sq % 8) as isize;

  let (mut r, mut f) = (rank + 1, file + 1);
  while r <= 7 && f <= 7 {
    let t = (r as usize) * 8 + (f as usize);
    attacks |= 1u64 << t;
    if (occupancy & (1u64 << t)) != 0 {
      break;
    }
    r += 1;
    f += 1;
  }
  (r, f) = (rank + 1, file - 1);
  while r <= 7 && f >= 0 {
    let t = (r as usize) * 8 + (f as usize);
    attacks |= 1u64 << t;
    if (occupancy & (1u64 << t)) != 0 {
      break;
    }
    r += 1;
    f -= 1;
  }
  (r, f) = (rank - 1, file + 1);
  while r >= 0 && f <= 7 {
    let t = (r as usize) * 8 + (f as usize);
    attacks |= 1u64 << t;
    if (occupancy & (1u64 << t)) != 0 {
      break;
    }
    r -= 1;
    f += 1;
  }
  (r, f) = (rank - 1, file - 1);
  while r >= 0 && f >= 0 {
    let t = (r as usize) * 8 + (f as usize);
    attacks |= 1u64 << t;
    if (occupancy & (1u64 << t)) != 0 {
      break;
    }
    r -= 1;
    f -= 1;
  }
  attacks
}

/// Generates sparse 64-bit candidates (ideal for magic bitboard
/// multiplication).
fn random_magic_candidate(seed: &mut u64) -> u64 {
  next_rand(seed) & next_rand(seed) & next_rand(seed)
}

fn find_magic(
  sq: usize,
  is_rook: bool,
  seed: &mut u64,
) -> (MagicEntry, Vec<Bitboard>) {
  let mask = if is_rook {
    rook_relevant_mask(sq)
  } else {
    bishop_relevant_mask(sq)
  };
  let bits = mask.count_ones();
  let shift = 64 - bits;
  let permutations = 1usize << bits;

  let mut occupancies = vec![0; permutations];
  let mut attacks = vec![0; permutations];

  for i in 0..permutations {
    occupancies[i] = set_occupancy(i, bits, mask);
    attacks[i] = if is_rook {
      rook_attacks_on_the_fly(sq, occupancies[i])
    } else {
      bishop_attacks_on_the_fly(sq, occupancies[i])
    };
  }

  let mut used = vec![u64::MAX; permutations];
  loop {
    let magic = random_magic_candidate(seed);
    if ((mask.wrapping_mul(magic)) & 0xFF00_0000_0000_0000).count_ones() < 6 {
      continue;
    }

    used.fill(u64::MAX);
    let mut fail = false;

    for i in 0..permutations {
      let idx = (occupancies[i].wrapping_mul(magic) >> shift) as usize;
      if used[idx] == u64::MAX {
        used[idx] = attacks[i];
      } else if used[idx] != attacks[i] {
        // Constructive collisions (same attack mask) are allowed; destructive
        // ones fail
        fail = true;
        break;
      }
    }

    if !fail {
      // Replace any unused slots with 0
      for slot in &mut used {
        if *slot == u64::MAX {
          *slot = 0;
        }
      }
      return (
        MagicEntry {
          mask,
          magic,
          shift,
          offset: 0,
        },
        used,
      );
    }
  }
}

fn get_magic_tables() -> &'static MagicTables {
  MAGIC_TABLES.get_or_init(|| {
    let mut seed = 0x1234_5678_9ABC_DEF0u64;
    let mut rook_attacks = Vec::with_capacity(102_400);
    let mut bishop_attacks = Vec::with_capacity(5_248);

    let rook_entries = std::array::from_fn(|sq| {
      let (mut entry, table) = find_magic(sq, true, &mut seed);
      entry.offset = rook_attacks.len();
      rook_attacks.extend(table);
      entry
    });

    let bishop_entries = std::array::from_fn(|sq| {
      let (mut entry, table) = find_magic(sq, false, &mut seed);
      entry.offset = bishop_attacks.len();
      bishop_attacks.extend(table);
      entry
    });

    MagicTables {
      rook_entries,
      bishop_entries,
      rook_attacks,
      bishop_attacks,
    }
  })
}

/// Call once at startup (e.g., in `main()` or `"uci"`) to avoid first-search
/// latency.
pub fn init_magic_bitboards() {
  let _ = get_magic_tables();
}

/// O(1) Magic Bitboard Rook attack lookup.
#[inline(always)]
pub fn rook_attacks(sq: usize, occupancy: Bitboard) -> Bitboard {
  let tables = get_magic_tables();
  let entry = &tables.rook_entries[sq];
  let blockers = occupancy & entry.mask;
  let idx = (blockers.wrapping_mul(entry.magic) >> entry.shift) as usize;
  tables.rook_attacks[entry.offset + idx]
}

/// O(1) Magic Bitboard Bishop attack lookup.
#[inline(always)]
pub fn bishop_attacks(sq: usize, occupancy: Bitboard) -> Bitboard {
  let tables = get_magic_tables();
  let entry = &tables.bishop_entries[sq];
  let blockers = occupancy & entry.mask;
  let idx = (blockers.wrapping_mul(entry.magic) >> entry.shift) as usize;
  tables.bishop_attacks[entry.offset + idx]
}

/// O(1) Magic Bitboard Queen attack lookup.
#[inline(always)]
pub fn queen_attacks(sq: usize, occupancy: Bitboard) -> Bitboard {
  rook_attacks(sq, occupancy) | bishop_attacks(sq, occupancy)
}

const MAX_PLY: usize = 64;

impl SearchState {
  /// Resets transient search heuristics at the start of a new search.
  pub fn clear_heuristics(&mut self) {
    self.killers = [[None; 2]; MAX_PLY];
    // Age history values rather than wiping completely so prior move knowledge
    // carries over
    for c in 0..2 {
      for from in 0..64 {
        for to in 0..64 {
          self.history[c][from][to] /= 2;
        }
      }
    }
    self.nodes = 0;
  }

  #[inline(always)]
  fn record_killer(&mut self, ply: usize, mv: Move) {
    if ply < MAX_PLY && self.killers[ply][0] != Some(mv) {
      self.killers[ply][1] = self.killers[ply][0];
      self.killers[ply][0] = Some(mv);
    }
  }

  #[inline(always)]
  fn record_history(&mut self, color: Color, mv: Move, depth: u32) {
    let bonus = (depth * depth) as i32;
    let entry = &mut self.history[color as usize][mv.from()][mv.to()];
    // Cap history score so it never overtakes killer moves or MVV-LVA captures
    *entry = (*entry + bonus).min(7_000);
  }

  /// Unified move ordering priority (higher score = searched earlier):
  /// 1. Transposition Table best move (1,000,000)
  /// 2. Captures (MVV-LVA: 100,000+) & Promotions (80,000+)
  /// 3. Primary Killer Move (9,000) & Secondary Killer Move (8,000)
  /// 4. History Heuristic score (0 .. 7,000)
  pub fn score_move(
    &self,
    board: &Board,
    mv: Move,
    tt_move: Option<Move>,
    ply: usize,
  ) -> i32 {
    if Some(mv) == tt_move {
      return 1_000_000;
    }

    let mut score = 0;
    let us = board.side_to_move;
    let them = us.flip();

    if mv.is_capture() {
      let attacker = board
        .find_piece_at(us, mv.from())
        .unwrap_or(Piece::Pawn) as usize;
      let victim = if mv.flag_bits() == MoveFlag::EnPassant as u16 {
        Piece::Pawn as usize
      } else {
        board
          .find_piece_at(them, mv.to())
          .unwrap_or(Piece::Pawn) as usize
      };
      score += 100_000 + PIECE_VALUES[victim] * 10 - PIECE_VALUES[attacker];
    }

    if mv.is_promotion()
      && let Some(promo) = mv.promotion_piece()
    {
      score += 80_000 + PIECE_VALUES[promo as usize];
    }

    // Quiet move ordering: Killers first, then History
    if !mv.is_capture() && !mv.is_promotion() {
      if ply < MAX_PLY {
        if self.killers[ply][0] == Some(mv) {
          return 9_000;
        }
        if self.killers[ply][1] == Some(mv) {
          return 8_000;
        }
      }
      score += self.history[us as usize][mv.from()][mv.to()];
    }

    score
  }
}

impl SearchState {
  /// Returns `true` if `hash` has already occurred within the reversible
  /// halfmove window. Assumes `self.rep_stack.last()` is the current
  /// position's hash.
  #[inline]
  pub fn is_repetition(&self, hash: u64, halfmove_clock: u16) -> bool {
    let len = self.rep_stack.len();
    if len < 3 {
      return false;
    }
    // `len - 1` is the current position; `len - 3` is 2 plies earlier (same
    // side to move). `halfmove_clock` plies back from `len - 1` reaches
    // index `(len - 1) - halfmove_clock`.
    let start = (len - 1).saturating_sub(halfmove_clock as usize);
    let mut idx = len - 3;

    loop {
      if self.rep_stack[idx] == hash {
        return true;
      }
      if idx < start + 2 {
        break;
      }
      idx -= 2;
    }

    false
  }
}

#[cfg(test)]
mod magic_tests {
  use super::*;

  #[test]
  fn test_magic_matches_classical_rays() {
    init_magic_bitboards();
    let mut seed = 0xCAFE_BABE_1234_5678u64;

    for sq in 0..64 {
      for _ in 0..200 {
        let occ = next_rand(&mut seed);
        assert_eq!(
          rook_attacks(sq, occ),
          rook_attacks_on_the_fly(sq, occ),
          "Rook magic mismatch on sq {}",
          sq
        );
        assert_eq!(
          bishop_attacks(sq, occ),
          bishop_attacks_on_the_fly(sq, occ),
          "Bishop magic mismatch on sq {}",
          sq
        );
      }
    }
  }
}

impl Board {
  /// Returns the Unicode symbol for the piece occupying `sq`, if any.
  fn unicode_piece_at(&self, sq: usize) -> Option<(Color, &'static str)> {
    if let Some(piece) = self.find_piece_at(Color::White, sq) {
      let glyph = match piece {
        Piece::Pawn => "♟",
        Piece::Knight => "♞",
        Piece::Bishop => "♝",
        Piece::Rook => "♜",
        Piece::Queen => "♛",
        Piece::King => "♚",
      };
      return Some((Color::White, glyph));
    }

    if let Some(piece) = self.find_piece_at(Color::Black, sq) {
      let glyph = match piece {
        Piece::Pawn => "♟",
        Piece::Knight => "♞",
        Piece::Bishop => "♝",
        Piece::Rook => "♜",
        Piece::Queen => "♛",
        Piece::King => "♚",
      };
      return Some((Color::Black, glyph));
    }

    None
  }

  /// Formats the castling rights bitflags as a standard FEN string (e.g.,
  /// "KQkq" or "-").
  pub fn castling_string(&self) -> String {
    let mut s = String::new();
    if (self.castling_rights & CASTLE_WK) != 0 {
      s.push('K');
    }
    if (self.castling_rights & CASTLE_WQ) != 0 {
      s.push('Q');
    }
    if (self.castling_rights & CASTLE_BK) != 0 {
      s.push('k');
    }
    if (self.castling_rights & CASTLE_BQ) != 0 {
      s.push('q');
    }
    if s.is_empty() {
      s.push('-');
    }
    s
  }

  /// Computes raw material balance (White minus Black) in centipawns.
  pub fn material_balance(&self) -> i32 {
    let mut diff = 0;
    // Exclude King (index 5) from material tally
    for p in 0..5 {
      let w_count = self.pieces[Color::White as usize][p].count_ones() as i32;
      let b_count = self.pieces[Color::Black as usize][p].count_ones() as i32;
      diff += (w_count - b_count) * PIECE_VALUES[p];
    }
    diff
  }

  /// Prints the board with ANSI colors, Unicode pieces, coordinates, and game
  /// state.
  pub fn print_board(&self) {
    println!("{}", self);
  }
}

impl std::fmt::Display for Board {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    // 24-bit ANSI TrueColor codes for high-contrast wooden squares
    const LIGHT_BG: &str = "\x1b[48;2;240;217;181m"; // #F0D9B5 (warm cream)
    const DARK_BG: &str = "\x1b[48;2;181;136;99m"; // #B58863 (classic wood)
    const EP_BG: &str = "\x1b[48;2;170;162;58m"; // Highlighted olive for en-passant square
    const WHITE_FG: &str = "\x1b[1;95m"; // Bold bright white
    const BLACK_FG: &str = "\x1b[1;38;2;25;25;25m"; // Bold near-black
    const LABEL_FG: &str = "\x1b[1;36m"; // Bold cyan for coordinates
    const RESET: &str = "\x1b[0m";

    writeln!(f)?;

    for rank in (0..8).rev() {
      write!(f, "  {}{} {} ", LABEL_FG, rank + 1, RESET)?;

      for file in 0..8 {
        let sq = rank * 8 + file;
        let is_light = (rank + file) % 2 != 0;

        let bg = if self.en_passant == Some(sq) {
          EP_BG
        } else if is_light {
          LIGHT_BG
        } else {
          DARK_BG
        };

        match self.unicode_piece_at(sq) {
          Some((Color::White, glyph)) => {
            write!(f, "{}{} {} {}", bg, WHITE_FG, glyph, RESET)?;
          },
          Some((Color::Black, glyph)) => {
            write!(f, "{}{} {} {}", bg, BLACK_FG, glyph, RESET)?;
          },
          None => {
            write!(f, "{}   {}", bg, RESET)?;
          },
        }
      }
      writeln!(f)?;
    }

    // File labels aligned to 3-char-wide squares
    writeln!(
      f,
      "     {} a  b  c  d  e  f  g  h {}\n",
      LABEL_FG, RESET
    )?;

    // State summary block
    let side_str = match self.side_to_move {
      Color::White => "White",
      Color::Black => "Black",
    };
    let ep_str = self
      .en_passant
      .map(square_to_uci)
      .unwrap_or_else(|| "-".to_string());
    let in_check = self.is_in_check(self.side_to_move);

    let mat_cp = self.material_balance();
    let eval_cp = self.evaluate();

    writeln!(
      f,
      "  Side to move : {} {}",
      side_str,
      if in_check {
        "\x1b[1;31m(CHECK)\x1b[0m"
      } else {
        ""
      }
    )?;
    writeln!(f, "  Castling     : {}", self.castling_string())?;
    writeln!(f, "  En Passant   : {}", ep_str)?;
    writeln!(
      f,
      "  Move Clocks  : Halfmove {} | Fullmove {}",
      self.halfmove_clock, self.fullmove_number
    )?;
    writeln!(
      f,
      "  Scores       : Material {:+.2} (White) | Static Eval {:+.2} ({})",
      mat_cp as f64 / 100.0,
      eval_cp as f64 / 100.0,
      side_str
    )?;
    writeln!(f, "  Zobrist Hash : {:#018x}\n", self.hash)
  }
}

#[cfg(test)]
mod display_tests {
  use super::*;

  #[test]
  fn test_print_example_positions() {
    // 1. Standard starting position
    let mut start = Board::start_pos();
    start.hash = start.compute_hash();
    println!("=== Starting Position ===");
    start.print_board();

    // 2. Kiwipete midgame position with en-passant target highlighted
    let kiwipete_fen =
      "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq e6 0 1";
    let mut kiwipete =
      Board::from_fen(kiwipete_fen).expect("Valid Kiwipete FEN");
    kiwipete.hash = kiwipete.compute_hash();
    println!("=== Kiwipete Position (with En Passant e6) ===");
    kiwipete.print_board();

    // 3. Tactical check position (Scholar's Mate)
    let checkmate_fen =
      "r1bqkb1r/pppp1Qpp/2n2n2/4p3/2B1P3/8/PPPP1PPP/RNB1K1NR b KQkq - 0 4";
    let mut mate = Board::from_fen(checkmate_fen).expect("Valid Checkmate FEN");
    mate.hash = mate.compute_hash();
    println!("=== Check / Mate Position ===");
    mate.print_board();
  }
}

impl Board {
  /// Returns `true` if `color` has at least one Knight, Bishop, Rook, or Queen.
  #[inline(always)]
  pub fn has_non_pawn_material(&self, color: Color) -> bool {
    let c = color as usize;
    (self.pieces[c][Piece::Knight as usize]
      | self.pieces[c][Piece::Bishop as usize]
      | self.pieces[c][Piece::Rook as usize]
      | self.pieces[c][Piece::Queen as usize])
      != 0
  }

  /// Creates a board copy where `side_to_move` passes their turn (used for Null
  /// Move Pruning).
  pub fn make_null_move(&self) -> Board {
    let mut next = *self;

    if let Some(ep) = self.en_passant {
      next.hash ^= ZOBRIST.en_passant[ep];
      next.en_passant = None;
    }

    next.side_to_move = self.side_to_move.flip();
    next.hash ^= ZOBRIST.side;
    next.halfmove_clock = next.halfmove_clock.saturating_add(1);
    next
  }
}

/// Computes a logarithmic LMR reduction based on remaining depth and legal move
/// index.
#[inline(always)]
fn lmr_reduction(depth: u32, moves_searched: usize) -> u32 {
  if depth >= 6 && moves_searched >= 6 {
    2
  } else {
    1
  }
}

#[cfg(test)]
mod nmp_lmr_tests {
  use super::*;

  #[test]
  fn test_null_move_zobrist_consistency() {
    let fen =
      "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq e6 0 1";
    let mut board = Board::from_fen(fen).unwrap();
    board.hash = board.compute_hash();

    let null_board = board.make_null_move();
    assert_eq!(null_board.side_to_move, Color::Black);
    assert_eq!(null_board.en_passant, None);
    assert_eq!(
      null_board.hash,
      null_board.compute_hash(),
      "Null move Zobrist hash must match full recomputation"
    );
  }

  #[test]
  fn test_zugzwang_guard_and_deep_tactics() {
    // Pawn endgame (no non-pawn material -> NMP disabled to prevent zugzwang
    // errors)
    let pawn_endgame =
      Board::from_fen("8/8/p1p5/1p5p/1P5p/8/PPP2K1p/4k3 w - - 0 1").unwrap();
    assert!(!pawn_endgame.has_non_pawn_material(Color::White));
    assert!(!pawn_endgame.has_non_pawn_material(Color::Black));

    // Tactical fork / mate puzzle at depth 6 with NMP + LMR active
    let mut tactic = Board::from_fen(
      "r1bqk2r/pppp1ppp/2n2n2/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR w KQkq - 4 4",
    )
    .unwrap();
    tactic.hash = tactic.compute_hash();

    let mut state = SearchState::new(
      18,
      Arc::new(AtomicBool::new(false)),
      Arc::new(AtomicBool::new(false)),
    );
    let limits = SearchLimits {
      depth: Some(6),
      ..Default::default()
    };
    let best =
      search_iterative(&tactic, limits, &mut state).expect("Should find mate");
    assert_eq!(best.to_uci(), "h5f7");
  }
}

impl Board {
  /// Returns a bitboard of all pieces (both White and Black) attacking `sq`
  /// given a custom `occ` bitboard (which updates as pieces are removed during
  /// SEE).
  pub fn attackers_to(&self, sq: usize, occ: Bitboard) -> Bitboard {
    let mut attackers = 0;

    // Pawns (reverse lookup uses opposite color table)
    attackers |= PAWN_ATTACKS[Color::Black as usize][sq]
      & self.pieces[Color::White as usize][Piece::Pawn as usize];
    attackers |= PAWN_ATTACKS[Color::White as usize][sq]
      & self.pieces[Color::Black as usize][Piece::Pawn as usize];

    // Knights
    attackers |= KNIGHT_ATTACKS[sq]
      & (self.pieces[Color::White as usize][Piece::Knight as usize]
        | self.pieces[Color::Black as usize][Piece::Knight as usize]);

    // Kings
    attackers |= KING_ATTACKS[sq]
      & (self.pieces[Color::White as usize][Piece::King as usize]
        | self.pieces[Color::Black as usize][Piece::King as usize]);

    // Bishops & Queens (diagonal rays)
    let bq = self.pieces[Color::White as usize][Piece::Bishop as usize]
      | self.pieces[Color::White as usize][Piece::Queen as usize]
      | self.pieces[Color::Black as usize][Piece::Bishop as usize]
      | self.pieces[Color::Black as usize][Piece::Queen as usize];
    attackers |= bishop_attacks(sq, occ) & bq;

    // Rooks & Queens (orthogonal rays)
    let rq = self.pieces[Color::White as usize][Piece::Rook as usize]
      | self.pieces[Color::White as usize][Piece::Queen as usize]
      | self.pieces[Color::Black as usize][Piece::Rook as usize]
      | self.pieces[Color::Black as usize][Piece::Queen as usize];
    attackers |= rook_attacks(sq, occ) & rq;

    attackers
  }

  /// Finds the least valuable attacker for `side` inside `attackers`,
  /// returning `(piece_type, attacker_square_bitboard)`.
  #[inline(always)]
  fn least_valuable_attacker(
    &self,
    attackers: Bitboard,
    side: Color,
  ) -> Option<(Piece, Bitboard)> {
    let c = side as usize;
    let piece_order = [
      Piece::Pawn,
      Piece::Knight,
      Piece::Bishop,
      Piece::Rook,
      Piece::Queen,
      Piece::King,
    ];

    for piece in piece_order {
      let subset = attackers & self.pieces[c][piece as usize];
      if subset != 0 {
        // Isolate the lowest set bit (`bb & bb.wrapping_neg()`)
        let lsb_bb = subset & subset.wrapping_neg();
        return Some((piece, lsb_bb));
      }
    }

    None
  }
}

impl Board {
  /// Computes the Static Exchange Evaluation (SEE) score in centipawns for
  /// `mv`. Returns a negative value if the capture sequence loses material.
  pub fn see(&self, mv: Move) -> i32 {
    let from = mv.from();
    let to = mv.to();
    let flag = mv.flag_bits();
    let mut side = self.side_to_move;

    let Some(mut attacker) = self.find_piece_at(side, from) else {
      return 0;
    };

    // Initial target value (0 for quiet moves, Pawn for En Passant)
    let mut gain = [0i32; 32];
    let mut depth = 0usize;

    gain[0] = if flag == MoveFlag::EnPassant as u16 {
      PIECE_VALUES[Piece::Pawn as usize]
    } else if let Some(victim) = self.find_piece_at(side.flip(), to) {
      PIECE_VALUES[victim as usize]
    } else {
      0
    };

    // Remove the initial attacker from occupancy (and the captured ep pawn if
    // applicable)
    let mut occ = self.all_pieces() ^ (1u64 << from);
    if flag == MoveFlag::EnPassant as u16 {
      let cap_sq = match side {
        Color::White => to - 8,
        Color::Black => to + 8,
      };
      occ ^= 1u64 << cap_sq;
    }

    // Account for promotion value gain on the initial move
    if mv.is_promotion()
      && let Some(promo) = mv.promotion_piece()
    {
      gain[0] +=
        PIECE_VALUES[promo as usize] - PIECE_VALUES[Piece::Pawn as usize];
      attacker = promo;
    }

    // Track X-ray-capable sliders to refresh diagonal/orthogonal attacks as
    // pieces vacate squares
    let diag_sliders = self.pieces[Color::White as usize]
      [Piece::Bishop as usize]
      | self.pieces[Color::White as usize][Piece::Queen as usize]
      | self.pieces[Color::Black as usize][Piece::Bishop as usize]
      | self.pieces[Color::Black as usize][Piece::Queen as usize];

    let ortho_sliders = self.pieces[Color::White as usize]
      [Piece::Rook as usize]
      | self.pieces[Color::White as usize][Piece::Queen as usize]
      | self.pieces[Color::Black as usize][Piece::Rook as usize]
      | self.pieces[Color::Black as usize][Piece::Queen as usize];

    let mut attackers = self.attackers_to(to, occ) & occ;

    loop {
      depth += 1;
      if depth >= 32 {
        break;
      }

      // Speculative score if the opponent captures our piece on `to` and we
      // stop
      gain[depth] = PIECE_VALUES[attacker as usize] - gain[depth - 1];

      // Pruning: if standing pat already beats or loses regardless of further
      // captures, stop
      if (-gain[depth - 1]).max(gain[depth]) < 0 {
        break;
      }

      side = side.flip();
      let Some((next_attacker, attacker_bb)) =
        self.least_valuable_attacker(attackers, side)
      else {
        break;
      };

      attacker = next_attacker;
      occ ^= attacker_bb;

      // Uncover any hidden X-ray bishop/rook/queen behind the vacated square
      if matches!(
        attacker,
        Piece::Pawn | Piece::Bishop | Piece::Rook | Piece::Queen
      ) {
        attackers |= bishop_attacks(to, occ) & diag_sliders;
        attackers |= rook_attacks(to, occ) & ortho_sliders;
      }
      attackers &= occ;
    }

    // Minimax backward pass: either side can choose to stop recapturing at any
    // step
    while depth > 1 {
      depth -= 1;
      gain[depth - 1] = -((-gain[depth - 1]).max(gain[depth]));
    }

    gain[0]
  }
}

#[cfg(test)]
mod see_tests {
  use super::*;

  #[test]
  fn test_see_basic_and_xray_exchanges() {
    // 1. Queen captures pawn defended by a pawn: +100 - 900 = -800
    let fen1 = "4k3/8/3p4/4p3/8/4Q3/8/4K3 w - - 0 1";
    let b1 = Board::from_fen(fen1).unwrap();
    let qxe5 = Move::new(E3, E5, MoveFlag::Capture);
    assert_eq!(b1.see(qxe5), -800);

    // 2. Pawn captures knight defended by a pawn: +320 - 100 = +220
    let fen2 = "4k3/8/3p4/4n3/3P4/8/8/4K3 w - - 0 1";
    let b2 = Board::from_fen(fen2).unwrap();
    let dxe5 = Move::new(D4, E5, MoveFlag::Capture);
    assert_eq!(b2.see(dxe5), 320);

    // 3. X-ray battery test:
    // White Rook on E1 backed by White Queen on E2 vs Black Rook on E8 backed
    // by Black Rook on E7 Sequence on E7: Rxe7 (+500), Rxe7 (-500), Qxe7
    // (+500) => net +500
    let fen3 = "4r1k1/4r3/8/8/8/8/4Q3/4R1K1 w - - 0 1";
    let b3 = Board::from_fen(fen3).unwrap();
    let rxe7 = Move::new(E1, E7, MoveFlag::Capture);
    assert_eq!(b3.see(rxe7), 500);
  }

  #[test]
  fn test_quiescence_ignores_losing_queen_capture() {
    // White Queen on E3 can take defended pawn on E5; stand-pat eval is better
    // than blundering Queen
    let fen = "4k3/8/3p4/4p3/8/4Q3/8/4K3 w - - 0 1";
    let board = Board::from_fen(fen).unwrap();
    let mut state = SearchState::new(
      18,
      Arc::new(AtomicBool::new(false)),
      Arc::new(AtomicBool::new(false)),
    );
    let score = quiescence(&board, -INF, INF, &mut state);
    assert_eq!(score, board.evaluate());
    assert!(
      score >= board.evaluate(),
      "Quiescence should stand pat rather than blunder Queen: {}",
      score
    );
  }
}

impl Board {
  /// Returns the standard FEN character for the piece on `sq`, if occupied.
  fn fen_char_at(&self, sq: usize) -> Option<char> {
    let colors = [
      (Color::White, ['P', 'N', 'B', 'R', 'Q', 'K']),
      (Color::Black, ['p', 'n', 'b', 'r', 'q', 'k']),
    ];

    for (color, chars) in colors {
      let c = color as usize;
      for p in 0..6 {
        if get_bit(self.pieces[c][p], sq) {
          return Some(chars[p]);
        }
      }
    }
    None
  }

  /// Exports the current `Board` state as a standard 6-field FEN string.
  pub fn to_fen(&self) -> String {
    let mut fen = String::with_capacity(90);

    // 1. Piece placement (Rank 8 down to Rank 1)
    for rank in (0..8).rev() {
      let mut empty_count = 0u8;

      for file in 0..8 {
        let sq = rank * 8 + file;
        if let Some(ch) = self.fen_char_at(sq) {
          if empty_count > 0 {
            fen.push((b'0' + empty_count) as char);
            empty_count = 0;
          }
          fen.push(ch);
        } else {
          empty_count += 1;
        }
      }

      if empty_count > 0 {
        fen.push((b'0' + empty_count) as char);
      }
      if rank > 0 {
        fen.push('/');
      }
    }

    // 2. Active color
    let side = match self.side_to_move {
      Color::White => 'w',
      Color::Black => 'b',
    };
    fen.push(' ');
    fen.push(side);

    // 3. Castling availability
    fen.push(' ');
    fen.push_str(&self.castling_string());

    // 4. En passant target square
    fen.push(' ');
    match self.en_passant {
      Some(ep) => fen.push_str(&square_to_uci(ep)),
      None => fen.push('-'),
    }

    // 5 & 6. Halfmove clock and fullmove number
    fen.push_str(&format!(
      " {} {}",
      self.halfmove_clock, self.fullmove_number
    ));
    fen
  }
}

#[cfg(test)]
mod fen_and_repetition_tests {
  use super::*;

  #[test]
  fn test_fen_round_trip() {
    let fens = [
      "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
      "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq e6 12 24",
      "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
      "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
    ];

    for fen in fens {
      let board = Board::from_fen(fen).expect("Valid FEN");
      assert_eq!(board.to_fen(), fen);
    }
  }

  #[test]
  fn test_repetition_detection_forces_draw_eval() {
    let mut state = SearchState::new(
      16,
      Arc::new(AtomicBool::new(false)),
      Arc::new(AtomicBool::new(false)),
    );

    // Simulate knight shuffle: Nf3 Nf6 Ng1 Ng8 -> back to start position
    let uci_moves = ["g1f3", "g8f6", "f3g1", "f6g8"];
    let mut board = handle_position(&["position", "startpos"], &mut state);

    for mv_str in uci_moves {
      let mv = parse_uci_move(&board, mv_str).unwrap();
      board = board.make_move(mv).unwrap();
      state.rep_stack.push(board.hash);
    }

    assert!(
      state.is_repetition(board.hash, board.halfmove_clock),
      "Repeated position should be detected on the stack"
    );
  }
}

/// Negamax with Alpha-Beta pruning, Transposition Table, and Quiescence Search.
pub fn alpha_beta_tt(
  board: &Board,
  orig_depth: u32,
  mut alpha: i32,
  beta: i32,
  ply: usize,
  allow_null: bool,
  state: &mut SearchState,
) -> i32 {
  state.nodes += 1;

  // 0. Draw detection: 50-move rule & repetition inside the search tree
  if ply > 0
    && (board.halfmove_clock >= 100
      || state.is_repetition(board.hash, board.halfmove_clock))
  {
    return 0;
  }

  let in_check = board.is_in_check(board.side_to_move);

  // Check Extension: extend 1 ply when in check, keeping `orig_depth` intact
  // for TT storage
  let search_depth = if in_check && ply < MAX_PLY - 1 {
    orig_depth + 1
  } else {
    orig_depth
  };

  let orig_alpha = alpha;
  let is_pv = beta - alpha > 1;
  let mut tt_move = None;

  // 1. Probe Transposition Table using nominal `orig_depth`
  if let Some(entry) = state.tt.probe(board.hash) {
    tt_move = entry.best_move;
    if entry.depth >= orig_depth && ply > 0 && !is_pv {
      let mut score = entry.score;
      if score > MATE_SCORE - 1000 {
        score -= ply as i32;
      } else if score < -MATE_SCORE + 1000 {
        score += ply as i32;
      }

      match entry.flag {
        TTFlag::Exact => return score,
        TTFlag::Alpha if score <= alpha => return alpha,
        TTFlag::Beta if score >= beta => return beta,
        _ => {},
      }
    }
  }

  // 2. Drop into Quiescence Search at horizon (guaranteed not to be in check
  //    here)
  if search_depth == 0 {
    return quiescence(board, alpha, beta, state);
  }

  // 3. Null Move Pruning (NMP)
  const NULL_MOVE_R: u32 = 2;
  if allow_null
    && ply > 0
    && !is_pv
    && !in_check
    && search_depth > NULL_MOVE_R
    && board.has_non_pawn_material(board.side_to_move)
  {
    let null_board = board.make_null_move();
    state.rep_stack.push(null_board.hash);
    let null_score = -alpha_beta_tt(
      &null_board,
      search_depth - 1 - NULL_MOVE_R,
      -beta,
      -beta + 1,
      ply + 1,
      false,
      state,
    );
    state.rep_stack.pop();

    if null_score >= beta {
      return if null_score >= MATE_SCORE - 1000 {
        beta
      } else {
        null_score
      };
    }
  }

  // 4. Order moves (TT move -> MVV-LVA -> Promotions -> Killers -> History)
  let mut moves = board.generate_pseudo_legal_moves();
  moves.sort_by_cached_key(|&mv| -state.score_move(board, mv, tt_move, ply));

  let mut legal_moves = 0usize;
  let mut best_score = -INF;
  let mut best_move = None;

  for mv in moves {
    if let Some(next) = board.make_move(mv) {
      legal_moves += 1;
      state.rep_stack.push(next.hash);

      let is_quiet = !mv.is_capture() && !mv.is_promotion();
      let gives_check = next.is_in_check(next.side_to_move);
      let is_killer = ply < MAX_PLY
        && (state.killers[ply][0] == Some(mv)
          || state.killers[ply][1] == Some(mv));

      let mut score;

      if legal_moves == 1 {
        score = -alpha_beta_tt(
          &next,
          search_depth - 1,
          -beta,
          -alpha,
          ply + 1,
          true,
          state,
        );
      } else {
        let can_reduce = search_depth >= 3
          && legal_moves >= 4
          && is_quiet
          && !in_check
          && !gives_check
          && !is_killer;

        if can_reduce {
          let r = lmr_reduction(search_depth, legal_moves);
          let reduced_depth = search_depth.saturating_sub(1 + r);

          score = -alpha_beta_tt(
            &next,
            reduced_depth,
            -alpha - 1,
            -alpha,
            ply + 1,
            true,
            state,
          );

          if score > alpha {
            score = -alpha_beta_tt(
              &next,
              search_depth - 1,
              -alpha - 1,
              -alpha,
              ply + 1,
              true,
              state,
            );
          }
        } else {
          score = -alpha_beta_tt(
            &next,
            search_depth - 1,
            -alpha - 1,
            -alpha,
            ply + 1,
            true,
            state,
          );
        }

        if score > alpha && score < beta {
          score = -alpha_beta_tt(
            &next,
            search_depth - 1,
            -beta,
            -alpha,
            ply + 1,
            true,
            state,
          );
        }
      }

      state.rep_stack.pop();

      if score > best_score {
        best_score = score;
        best_move = Some(mv);
      }
      if score > alpha {
        alpha = score;
      }
      if alpha >= beta {
        if is_quiet {
          state.record_killer(ply, mv);
          state.record_history(board.side_to_move, mv, search_depth);
        }
        break;
      }
    }
  }

  if legal_moves == 0 {
    return if in_check {
      -MATE_SCORE + (ply as i32)
    } else {
      0
    };
  }

  // 5. Store result in Transposition Table using nominal `orig_depth`
  let flag = if best_score <= orig_alpha {
    TTFlag::Alpha
  } else if best_score >= beta {
    TTFlag::Beta
  } else {
    TTFlag::Exact
  };

  let mut stored_score = best_score;
  if stored_score > MATE_SCORE - 1000 {
    stored_score += ply as i32;
  } else if stored_score < -MATE_SCORE + 1000 {
    stored_score -= ply as i32;
  }

  state.tt.store(TTEntry {
    key: board.hash,
    depth: orig_depth,
    score: stored_score,
    flag,
    best_move,
  });

  best_score
}

#[cfg(test)]
mod aspiration_and_extension_tests {
  use super::*;

  #[test]
  fn test_check_extension_finds_deep_forcing_mate() {
    init_magic_bitboards();
    // f8 is empty so 1. Re8+ is check! Black's only legal move is 1... Rxe8,
    // followed by 2. Qxe8#
    let fen = "2r3k1/5ppp/8/8/8/8/4RPPP/4Q1K1 w - - 0 1";
    let mut board = Board::from_fen(fen).unwrap();
    board.hash = board.compute_hash();
    println!(
      "Initial legal moves from parsed fen: {:#?}",
      board
        .generate_legal_moves()
        .into_iter()
        .map(|s| s.to_uci())
        .collect::<Vec<_>>()
        .join(", ")
    );

    // Step-by-step tactical line verification: 1. Re8+ Rxe8 2. Qxe8#
    let re8 = parse_uci_move(&board, "e2e8").expect("e2e8 must be legal");
    let b1 = board.make_move(re8).expect("e2e8 make_move");
    assert!(
      b1.is_in_check(Color::Black),
      "Black must be in check after 1. Re8+"
    );
    assert_eq!(
      b1.generate_legal_moves().len(),
      1,
      "Black must have only 1 legal reply (1... Rxe8)"
    );

    let rxe8 = parse_uci_move(&b1, "c8e8").expect("c8e8 must be legal");
    let b2 = b1.make_move(rxe8).expect("c8e8 make_move");

    let qxe8 = parse_uci_move(&b2, "e1e8").expect("e1e8 must be legal");
    let b3 = b2.make_move(qxe8).expect("e1e8 make_move");
    assert!(
      b3.is_in_check(Color::Black),
      "Black must be in check after 2. Qxe8#"
    );
    assert_eq!(
      b3.generate_legal_moves().len(),
      0,
      "Black must have 0 legal moves after 2. Qxe8#"
    );

    // Verify the search engine finds 1. Re8+ and the full mate-in-2 PV
    let mut state = SearchState::new(
      18,
      Arc::new(AtomicBool::new(false)),
      Arc::new(AtomicBool::new(false)),
    );
    let limits = SearchLimits {
      depth: Some(3),
      ..Default::default()
    };
    let best = search_iterative(&board, limits, &mut state)
      .expect("Should find back-rank mate");
    assert_eq!(best.to_uci(), "e2e8");

    let pv_str = state.tt.format_pv(&board, 10);
    assert_eq!(pv_str, "e2e8 c8e8 e1e8");
  }

  #[test]
  fn test_aspiration_windows_handle_tactical_swing() {
    init_magic_bitboards();
    // Kiwipete tactical middlegame searched to depth 6 with aspiration windows
    // active
    let fen =
      "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
    let mut board = Board::from_fen(fen).unwrap();
    board.hash = board.compute_hash();

    let mut state = SearchState::new(
      18,
      Arc::new(AtomicBool::new(false)),
      Arc::new(AtomicBool::new(false)),
    );
    let limits = SearchLimits {
      depth: Some(6),
      ..Default::default()
    };
    let best = search_iterative(&board, limits, &mut state);
    assert!(
      best.is_some(),
      "Aspiration window search should return a valid move"
    );
  }
}

use std::time::{Duration, Instant};

#[derive(Copy, Clone, Debug, Default)]
pub struct SearchLimits {
  pub depth:     Option<u32>,
  pub movetime:  Option<u64>,
  pub wtime:     Option<u64>,
  pub btime:     Option<u64>,
  pub winc:      Option<u64>,
  pub binc:      Option<u64>,
  pub movestogo: Option<u32>,
  pub infinite:  bool,
  pub ponder:    bool,
}

impl SearchLimits {
  /// Calculates the allocated thinking `Duration` for this search.
  pub fn compute_budget(&self, side: Color) -> Option<Duration> {
    if self.infinite || self.ponder {
      return None;
    }

    if let Some(mt) = self.movetime {
      let safe_ms = mt.saturating_sub(15).max(1);
      return Some(Duration::from_millis(safe_ms));
    }

    let (time_left, inc) = match side {
      Color::White => (self.wtime, self.winc.unwrap_or(0)),
      Color::Black => (self.btime, self.binc.unwrap_or(0)),
    };

    if let Some(rem_ms) = time_left {
      let moves_to_go = self.movestogo.unwrap_or(30).max(1) as u64;
      let base_alloc = rem_ms / moves_to_go + (inc * 3) / 4;
      let max_alloc = rem_ms / 2;
      let budget_ms = base_alloc.min(max_alloc).saturating_sub(15).max(1);
      return Some(Duration::from_millis(budget_ms));
    }

    None
  }

  /// Calculates the absolute `Instant` deadline from now.
  pub fn compute_deadline(&self, side: Color) -> Option<Instant> {
    self
      .compute_budget(side)
      .map(|budget| Instant::now() + budget)
  }
}

use std::{
  sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
  },
  thread,
};

pub struct SearchState {
  pub tt:             TranspositionTable,
  pub killers:        [[Option<Move>; 2]; MAX_PLY],
  pub history:        [[[i32; 64]; 64]; 2],
  pub rep_stack:      Vec<u64>,
  pub nodes:          u64,
  pub deadline:       Option<Instant>,
  pub pending_budget: Option<Duration>,
  pub stopped:        bool,
  pub stop_flag:      Arc<AtomicBool>,
  pub ponder_flag:    Arc<AtomicBool>,
}

impl SearchState {
  pub fn new(
    tt_size_pow2: usize,
    stop_flag: Arc<AtomicBool>,
    ponder_flag: Arc<AtomicBool>,
  ) -> Self {
    Self {
      tt: TranspositionTable::new(tt_size_pow2),
      killers: [[None; 2]; MAX_PLY],
      history: [[[0; 64]; 64]; 2],
      rep_stack: Vec::with_capacity(256),
      nodes: 0,
      deadline: None,
      pending_budget: None,
      stopped: false,
      stop_flag,
      ponder_flag,
    }
  }

  /// Starts the clock countdown from `Instant::now()` if `ponderhit` was
  /// received. Returns `true` if a transition just occurred.
  #[inline(always)]
  pub fn activate_ponderhit(&mut self) -> bool {
    if self.deadline.is_none()
      && !self.ponder_flag.load(Ordering::Relaxed)
      && let Some(budget) = self.pending_budget.take()
    {
      self.deadline = Some(Instant::now() + budget);
      return true;
    }
    false
  }

  /// Checks `stop_flag`, `ponderhit` transitions, and clock deadlines every
  /// 2,048 nodes.
  #[inline(always)]
  pub fn check_time(&mut self) {
    if (self.nodes & 2047) == 0 {
      if self.stop_flag.load(Ordering::Relaxed) {
        self.stopped = true;
        return;
      }

      self.activate_ponderhit();

      if let Some(deadline) = self.deadline
        && Instant::now() >= deadline
      {
        self.stopped = true;
      }
    }
  }
}

/// Searches capture/promotion chains until a quiet position is reached.
pub fn quiescence(
  board: &Board,
  mut alpha: i32,
  beta: i32,
  state: &mut SearchState,
) -> i32 {
  state.nodes += 1;
  state.check_time();
  if state.stopped {
    return 0;
  }

  let stand_pat = board.evaluate();
  if stand_pat >= beta {
    return beta;
  }
  if stand_pat > alpha {
    alpha = stand_pat;
  }

  let mut moves = board.generate_pseudo_legal_moves();
  moves.retain(|&mv| mv.is_capture() || mv.is_promotion());
  moves.sort_by_cached_key(|&mv| -board.score_move(mv));

  for mv in moves {
    if !mv.is_promotion() && board.see(mv) < 0 {
      continue;
    }

    if let Some(next) = board.make_move(mv) {
      let score = -quiescence(&next, -beta, -alpha, state);
      if state.stopped {
        return 0;
      }
      if score >= beta {
        return beta;
      }
      if score > alpha {
        alpha = score;
      }
    }
  }

  alpha
}

/// Runs Iterative Deepening up to `max_depth`, printing UCI `info` lines along
/// the way.
pub fn search_iterative(
  board: &Board,
  limits: SearchLimits,
  state: &mut SearchState,
) -> Option<Move> {
  let mut start_time = Instant::now();
  state.clear_heuristics();
  state.stopped = false;
  if limits.ponder {
    state.ponder_flag.store(true, Ordering::Relaxed);
    state.deadline = None;
    let mut normal_limits = limits;
    normal_limits.ponder = false;
    state.pending_budget = normal_limits.compute_budget(board.side_to_move);
  } else {
    state.ponder_flag.store(false, Ordering::Relaxed);
    state.pending_budget = None;
    state.deadline = limits.compute_deadline(board.side_to_move);
  }

  // Ensure root hash is present on the repetition stack
  if state.rep_stack.last().copied() != Some(board.hash) {
    state.rep_stack.push(board.hash);
  }

  let max_depth = limits.depth.unwrap_or(MAX_PLY as u32);
  let mut best_move = None;
  let mut prev_score: i32 = 0;

  for depth in 1..=max_depth {
    if state.activate_ponderhit() {
      start_time = Instant::now();
    }

    // Soft time stop: don't start a new iteration if >60% of allocated time is
    // already spent
    if depth > 1
      && let Some(deadline) = state.deadline
    {
      let total = deadline.saturating_duration_since(start_time);
      if start_time.elapsed() >= (total * 3) / 5 {
        break;
      }
    }

    // Aspiration Windows from depth 4 onward
    let mut delta = 35;
    let (mut alpha, mut beta) =
      if depth >= 4 && prev_score.abs() < MATE_SCORE - 1000 {
        (
          (prev_score - delta).max(-INF),
          (prev_score + delta).min(INF),
        )
      } else {
        (-INF, INF)
      };

    let score = loop {
      let s = alpha_beta_tt(board, depth, alpha, beta, 0, true, state);

      if state.stopped {
        break s;
      }

      if s <= alpha {
        // Fail-low: true score is <= alpha; widen lower bound
        beta = (alpha + beta) / 2;
        alpha = (s - delta).max(-INF);
      } else if s >= beta {
        // Fail-high: true score is >= beta; widen upper bound
        beta = (s + delta).min(INF);
      } else {
        // Score landed strictly inside (alpha, beta)
        break s;
      }

      delta *= 2;
      if delta > 500 {
        alpha = -INF;
        beta = INF;
      }
    };

    // Discard incomplete depth if hard deadline fired mid-search
    if state.stopped {
      break;
    }

    prev_score = score;
    let elapsed_ms = start_time.elapsed().as_millis().max(1) as u64;
    let nps = (state.nodes * 1000) / elapsed_ms;

    // Extract full PV line by walking the Transposition Table (allow extra
    // plies for check extensions)
    let pv_moves = state.tt.extract_pv(board, (depth as usize) + 8);
    if let Some(&root_best) = pv_moves.first() {
      best_move = Some(root_best);
      let pv_str = pv_moves
        .iter()
        .map(|mv| mv.to_uci())
        .collect::<Vec<_>>()
        .join(" ");

      if score.abs() >= MATE_SCORE - 1000 {
        let plies_to_mate = MATE_SCORE - score.abs();
        let moves_to_mate = (plies_to_mate + 1) / 2;
        let signed_mate = if score > 0 {
          moves_to_mate
        } else {
          -moves_to_mate
        };
        println!(
          "info depth {} score mate {} nodes {} nps {} time {} pv {}",
          depth, signed_mate, state.nodes, nps, elapsed_ms, pv_str
        );
      } else {
        println!(
          "info depth {} score cp {} nodes {} nps {} time {} pv {}",
          depth, score, state.nodes, nps, elapsed_ms, pv_str
        );
      }
    }

    // Stop early if a forced mate is found and no fixed depth was requested
    if limits.depth.is_none() && score.abs() >= MATE_SCORE - 100 {
      break;
    }
  }

  best_move
}

fn parse_go_limits(tokens: &[&str]) -> SearchLimits {
  let mut limits = SearchLimits::default();
  let mut i = 1;

  while i < tokens.len() {
    match tokens[i] {
      "depth" => {
        if let Some(v) = tokens.get(i + 1).and_then(|s| s.parse().ok()) {
          limits.depth = Some(v);
          i += 1;
        }
      },
      "movetime" => {
        if let Some(v) = tokens.get(i + 1).and_then(|s| s.parse().ok()) {
          limits.movetime = Some(v);
          i += 1;
        }
      },
      "wtime" => {
        if let Some(v) = tokens.get(i + 1).and_then(|s| s.parse().ok()) {
          limits.wtime = Some(v);
          i += 1;
        }
      },
      "btime" => {
        if let Some(v) = tokens.get(i + 1).and_then(|s| s.parse().ok()) {
          limits.btime = Some(v);
          i += 1;
        }
      },
      "winc" => {
        if let Some(v) = tokens.get(i + 1).and_then(|s| s.parse().ok()) {
          limits.winc = Some(v);
          i += 1;
        }
      },
      "binc" => {
        if let Some(v) = tokens.get(i + 1).and_then(|s| s.parse().ok()) {
          limits.binc = Some(v);
          i += 1;
        }
      },
      "movestogo" => {
        if let Some(v) = tokens.get(i + 1).and_then(|s| s.parse().ok()) {
          limits.movestogo = Some(v);
          i += 1;
        }
      },
      "infinite" => limits.infinite = true,
      "ponder" => limits.ponder = true,
      _ => {},
    }
    i += 1;
  }

  // Default to depth 6 if `go` was sent with no limits at all
  if limits.depth.is_none()
    && limits.movetime.is_none()
    && limits.wtime.is_none()
    && limits.btime.is_none()
    && !tokens.contains(&"infinite")
  {
    limits.depth = Some(6);
  }

  limits
}

#[cfg(test)]
mod time_management_tests {
  use super::*;

  #[test]
  fn test_movetime_respects_deadline() {
    init_magic_bitboards();
    let fen =
      "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
    let mut board = Board::from_fen(fen).unwrap();
    board.hash = board.compute_hash();

    let mut state = SearchState::new(
      18,
      Arc::new(AtomicBool::new(false)),
      Arc::new(AtomicBool::new(false)),
    );
    let limits = SearchLimits {
      movetime: Some(100), // 100ms budget
      ..Default::default()
    };

    let start = Instant::now();
    let best = search_iterative(&board, limits, &mut state);
    let elapsed = start.elapsed();

    assert!(
      best.is_some(),
      "Should return a valid move before timeout"
    );
    assert!(
      elapsed < Duration::from_millis(200),
      "Search exceeded movetime budget significantly: {:?}",
      elapsed
    );
  }
}

#[cfg(test)]
mod pv_tests {
  use super::*;

  #[test]
  fn test_full_pv_extraction() {
    init_magic_bitboards();
    // Alekhine's Gun mate in 2: 1. Re8 Rxe8 2. Qxe8#
    let fen = "2r3k1/5ppp/8/8/8/8/4RPPP/4Q1K1 w - - 0 1";
    let mut board = Board::from_fen(fen).unwrap();
    board.hash = board.compute_hash();

    let mut state = SearchState::new(
      18,
      Arc::new(AtomicBool::new(false)),
      Arc::new(AtomicBool::new(false)),
    );
    let limits = SearchLimits {
      depth: Some(3),
      ..Default::default()
    };

    let best =
      search_iterative(&board, limits, &mut state).expect("Should find mate");
    assert_eq!(best.to_uci(), "e2e8");

    let pv_str = state.tt.format_pv(&board, 10);
    assert_eq!(pv_str, "e2e8 c8e8 e1e8");
  }
}

#[cfg(test)]
mod stop_signal_tests {
  use super::*;

  #[test]
  fn test_atomic_stop_interrupts_infinite_search() {
    init_magic_bitboards();
    let fen =
      "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
    let mut board = Board::from_fen(fen).unwrap();
    board.hash = board.compute_hash();

    let stop_flag = Arc::new(AtomicBool::new(false));
    let worker_flag = Arc::clone(&stop_flag);

    let handle = thread::spawn(move || {
      let mut state =
        SearchState::new(18, worker_flag, Arc::new(AtomicBool::new(false)));
      let limits = SearchLimits {
        infinite: true,
        ..Default::default()
      };
      search_iterative(&board, limits, &mut state)
    });

    // Let the infinite search run for 60ms, then send `stop`
    thread::sleep(Duration::from_millis(60));
    let stop_time = Instant::now();
    stop_flag.store(true, Ordering::Relaxed);

    let best = handle.join().expect("Worker thread panicked");
    let reaction_time = stop_time.elapsed();

    assert!(
      best.is_some(),
      "Interrupted infinite search must still return a best move"
    );
    assert!(
      reaction_time < Duration::from_millis(50),
      "Search took too long to react to stop signal: {:?}",
      reaction_time
    );
  }
}

/// Spawns a background thread that reads UCI commands from `reader` without
/// blocking search. Immediately updates `stop_flag` on `stop`/`quit` and
/// `ponder_flag` on `ponderhit`.
pub fn spawn_input_reader<R: BufRead + Send + 'static>(
  mut reader: R,
  stop_flag: Arc<AtomicBool>,
  ponder_flag: Arc<AtomicBool>,
) -> mpsc::Receiver<String> {
  let (tx, rx) = mpsc::channel::<String>();
  thread::spawn(move || {
    let mut line = String::new();
    loop {
      line.clear();
      match reader.read_line(&mut line) {
        Ok(0) | Err(_) => {
          // EOF or closed pipe: interrupt any running search and exit
          stop_flag.store(true, Ordering::Relaxed);
          break;
        },
        Ok(_) => {
          let trimmed = line.trim();
          if trimmed.is_empty() {
            continue;
          }

          // In `spawn_input_reader`:
          match trimmed {
            "stop" | "quit" => {
              stop_flag.store(true, Ordering::Relaxed);
            },
            "ponderhit" => {
              ponder_flag.store(false, Ordering::Relaxed);
            },
            _ if trimmed.starts_with("go") => {
              // Clear `stop_flag` at the exact moment `go` arrives in the input
              // stream, so a `stop` sent *after* this `go` can
              // never be overwritten!
              stop_flag.store(false, Ordering::Relaxed);
            },
            _ => {},
          }

          let is_quit = trimmed == "quit";
          if tx.send(trimmed.to_string()).is_err() || is_quit {
            break;
          }
        },
      }
    }
  });

  rx
}

/// Executes the main UCI protocol loop over any buffered reader (used by
/// `uci_loop` and tests).
pub fn run_uci_with_reader<R: BufRead + Send + 'static>(reader: R) {
  init_magic_bitboards();

  let stop_flag = Arc::new(AtomicBool::new(false));
  let ponder_flag = Arc::new(AtomicBool::new(false));
  let rx = spawn_input_reader(
    reader,
    Arc::clone(&stop_flag),
    Arc::clone(&ponder_flag),
  );

  let mut stdout = io::stdout();
  let mut board = Board::start_pos();
  board.hash = board.compute_hash();

  let mut state =
    SearchState::new(20, Arc::clone(&stop_flag), Arc::clone(&ponder_flag));
  state.rep_stack.push(board.hash);

  while let Ok(line) = rx.recv() {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    if tokens.is_empty() {
      continue;
    }

    match tokens[0] {
      "uci" => {
        println!("id name RustBitboardEngine");
        println!("id author TralahM");
        println!("option name Ponder type check default true");
        println!("uciok");
      },
      "isready" => {
        println!("readyok");
      },
      "ucinewgame" => {
        board = Board::start_pos();
        board.hash = board.compute_hash();
        state = SearchState::new(
          20,
          Arc::clone(&stop_flag),
          Arc::clone(&ponder_flag),
        );
        state.rep_stack.push(board.hash);
      },
      "position" => {
        board = handle_position(&tokens, &mut state);
      },
      "go" => {
        let limits = parse_go_limits(&tokens);
        if let Some(best) = search_iterative(&board, limits, &mut state) {
          println!("bestmove {}", best.to_uci());
        } else {
          println!("bestmove 0000");
        }
      },
      "stop" | "ponderhit" => {
        // Already handled asynchronously in `spawn_input_reader` via atomic
        // flags
      },
      "quit" => break,
      _ => {},
    }

    let _ = stdout.flush();
  }
}

/// Entry point for standard UCI communication over `stdin`/`stdout`.
/// Main Universal Chess Interface (UCI) loop.
pub fn uci_loop() {
  run_uci_with_reader(io::BufReader::new(io::stdin()));
}

#[cfg(test)]
mod uci_stop_tests {
  use std::io::Read;

  use super::*;

  /// Simple channel-backed reader for feeding timed UCI commands in tests.
  struct ChannelReader {
    rx:  mpsc::Receiver<Vec<u8>>,
    buf: Vec<u8>,
    pos: usize,
  }

  impl Read for ChannelReader {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
      while self.pos >= self.buf.len() {
        match self.rx.recv() {
          Ok(chunk) => {
            self.buf = chunk;
            self.pos = 0;
          },
          Err(_) => return Ok(0), // EOF
        }
      }
      let n = (self.buf.len() - self.pos).min(out.len());
      out[..n].copy_from_slice(&self.buf[self.pos..self.pos + n]);
      self.pos += n;
      Ok(n)
    }
  }

  #[test]
  fn test_uci_stop_interrupts_infinite_and_ponder() {
    // Pre-warm magic tables so debug-mode table generation isn't counted in the
    // timer
    init_magic_bitboards();
    let (tx, rx) = mpsc::channel::<Vec<u8>>();
    let reader = io::BufReader::new(ChannelReader {
      rx,
      buf: Vec::new(),
      pos: 0,
    });

    let uci_thread = thread::spawn(move || {
      run_uci_with_reader(reader);
    });

    tx.send(b"uci\nisready\nposition startpos\ngo infinite\n".to_vec())
      .unwrap();
    thread::sleep(Duration::from_millis(50));

    // 1. Interrupt `go infinite` and give it a brief moment to unwind
    let t0 = Instant::now();
    tx.send(b"stop\n".to_vec()).unwrap();
    thread::sleep(Duration::from_millis(20));

    // 2. Start `go ponder`, let it search for 50ms, then interrupt it
    tx.send(b"go ponder wtime 60000 btime 60000\n".to_vec())
      .unwrap();
    thread::sleep(Duration::from_millis(50));
    tx.send(b"stop\nquit\n".to_vec()).unwrap();

    uci_thread
      .join()
      .expect("UCI thread should exit cleanly");
    assert!(t0.elapsed() < Duration::from_millis(500));
  }
}
