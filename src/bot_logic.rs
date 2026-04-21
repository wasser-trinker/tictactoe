use crate::{detect_win_possibility::detect_win, inputs::Spielfeld};
use rand::Rng;

pub fn bot_logic(board: &[Spielfeld; 9]) -> usize {
    if board
        .iter()
        .filter(|feld| **feld != Spielfeld::Leer)
        .count()
        == 1
    {
        if board[4] == Spielfeld::X { 1 } else { 5 }
    } else if board
        .iter()
        .filter(|feld| **feld != Spielfeld::Leer)
        .count()
        == 3
    {
        if board[0] == Spielfeld::X && board[8] == Spielfeld::X {
            2
        } else if board[2] == Spielfeld::X && board[6] == Spielfeld::X {
            2
        } else if board[4] == Spielfeld::X && board[8] == Spielfeld::X {
            3
        } else if board[0] == Spielfeld::X && board[7] == Spielfeld::X {
            7
        } else if board[0] == Spielfeld::X && board[5] == Spielfeld::X {
            3
        } else if board[2] == Spielfeld::X && board[3] == Spielfeld::X {
            1
        } else if board[2] == Spielfeld::X && board[7] == Spielfeld::X {
            8
        } else if board[1] == Spielfeld::X && board[6] == Spielfeld::X {
            1
        } else if board[5] == Spielfeld::X && board[6] == Spielfeld::X {
            8
        } else if board[3] == Spielfeld::X && board[8] == Spielfeld::X {
            7
        } else if board[1] == Spielfeld::X && board[8] == Spielfeld::X {
            3
        } else {
            bot_logic_small(board)
        }
    } else {
        bot_logic_small(board)
    }
}

fn bot_logic_small(board: &[Spielfeld; 9]) -> usize {
    if let Some(index) = detect_win(board, false) {
        index + 1
    } else if let Some(index) = detect_win(board, true) {
        index + 1
    } else {
        rand::thread_rng().gen_range(1..=9)
    }
}
