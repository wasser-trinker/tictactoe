use crate::inputs::Spielfeld;

pub fn detect_win_small(
    board: &[Spielfeld; 9],
    player: bool,
    indexes: &[usize; 3],
) -> Option<usize> {
    let player_feld = if player { Spielfeld::X } else { Spielfeld::O };
    if board[indexes[0]] == player_feld
        && board[indexes[1]] == player_feld
        && board[indexes[2]] == Spielfeld::Leer
    {
        Some(indexes[2])
    } else if board[indexes[0]] == player_feld
        && board[indexes[1]] == Spielfeld::Leer
        && board[indexes[2]] == player_feld
    {
        Some(indexes[1])
    } else if board[indexes[0]] == Spielfeld::Leer
        && board[indexes[1]] == player_feld
        && board[indexes[2]] == player_feld
    {
        Some(indexes[0])
    } else {
        None
    }
}

pub fn detect_win(board: &[Spielfeld; 9], player: bool) -> Option<usize> {
    const WIN_OPTIONS: [[usize; 3]; 8] = [
        [0, 1, 2],
        [3, 4, 5],
        [6, 7, 8],
        [0, 3, 6],
        [1, 4, 7],
        [2, 5, 8],
        [0, 4, 8],
        [2, 4, 6],
    ];

    for win_option in &WIN_OPTIONS {
        if let Some(index) = detect_win_small(board, player, win_option) {
            return Some(index);
        }
    }

    None
}
