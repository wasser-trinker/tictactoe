use std::io;

use crate::check_winner::check_winner;

use crate::bot_logic::bot_logic;

use crate::inputs::is_field_free;
use crate::{
    board::print_board,
    inputs::{Spielfeld, get_input, is_draw},
};

pub fn start_screen() {
    println!("Drücke 1 um gegen einen Bot zu spielen");
    println!("\nDrücke 2 um mit deinem Freund zu spielen");

    let mut spiel_start_eingabe = String::new();

    get_input(&mut spiel_start_eingabe);

    let spiel_start_eingabe: u8 = match spiel_start_eingabe.trim().parse() {
        Ok(num) => num,
        Err(_) => 3,
    };

    if spiel_start_eingabe == 1 {
        game_screen_solo();
    } else if spiel_start_eingabe == 2 {
        game_screen_duos()
    } else if spiel_start_eingabe == 3 {
        println!("Bitte gebe eine gezeigte Option ein");
        start_screen()
    } else {
        println!("Bitte gebe eine gezeigte Option ein");
        start_screen()
    }
}

pub fn game_screen_duos() {
    let mut board = [Spielfeld::Leer; 9];

    let mut is_player_x = true;

    print_board(&board);

    loop {
        let mut feld_nummer = String::new();

        feld_nummer.clear();
        if is_player_x {
            println!("\nSpieler X wähle ein Feld (1-9)");
        } else {
            println!("\nSpieler O wähle ein Feld (1-9)");
        }

        io::stdin()
            .read_line(&mut feld_nummer)
            .expect("Failed to get input");

        let feld_nummer: usize = match feld_nummer.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("\n Bitte nur das Feld eingeben.");
                continue;
            }
        };
        if !(1..=9).contains(&feld_nummer) {
            continue;
        }

        if board[feld_nummer - 1] != Spielfeld::Leer {
            println!("Diese Spielfeld ist belegt!");
            println!("Bitte geben sie ein neues feld an.");
            continue;
        }

        if is_player_x {
            board[feld_nummer - 1] = Spielfeld::X;
            is_player_x = false;
        } else {
            board[feld_nummer - 1] = Spielfeld::O;
            is_player_x = true;
        }
        print_board(&board);

        match check_winner(&board) {
            // is_player_x ist der boolean der guckt ob Spiler X oder O dran ist
            Some(is_player_x) => {
                if is_player_x {
                    println!("Player X wins!");
                    break;
                } else {
                    println!("Player O wins!");
                    break;
                }
            }
            None => {}
        }
        if is_draw(&board) {
            println!("Unentschieden!");
            break;
        }
    }

    end_screen()
}

pub fn game_screen_solo() {
    let mut board = [Spielfeld::Leer; 9];

    let mut is_player_x = true;

    print_board(&board);

    loop {
        match check_winner(&board) {
            // is_player_x ist der boolean der guckt ob Spiler X oder O dran ist
            Some(is_player_x) => {
                if is_player_x {
                    println!("Player X wins!");
                    break;
                } else {
                    println!("Player O wins!");
                    break;
                }
            }
            None => {}
        }

        let mut feld_nummer = String::new();

        feld_nummer.clear();
        if is_player_x {
            println!("\nSpieler X wähle ein Feld (1-9)");
            io::stdin()
                .read_line(&mut feld_nummer)
                .expect("Bitte gib eine Nummer von 1-9 an!");
        } else {
            let bot_feld_nummer = bot_logic(&board);

            let free = is_field_free(&board, bot_feld_nummer - 1);

            if free {
                board[bot_feld_nummer - 1] = Spielfeld::O;
                is_player_x = true;
                print_board(&board);
                println!("{feld_nummer}");
                continue;
            };
        }

        let feld_nummer: usize = match feld_nummer.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
        if !(1..=9).contains(&feld_nummer) {
            continue;
        }

        if board[feld_nummer - 1] != Spielfeld::Leer {
            println!("Diese Spielfeld ist belegt!");
            println!("Bitte geben sie ein neues feld an.");
            continue;
        }

        if is_player_x {
            board[feld_nummer - 1] = Spielfeld::X;
            is_player_x = false;
        }
        match check_winner(&board) {
            // is_player_x ist der boolean der guckt ob Spiler X oder O dran ist
            Some(is_player_x) => {
                if is_player_x {
                    println!("Player X wins!");
                    break;
                } else {
                    println!("Player O wins!");
                    break;
                }
            }
            None => {}
        }
        if is_draw(&board) {
            // .iter() geht durch jedes einzelne array durch mit .all und guckt ob igendeins Leer ist. wenn ncht dann ist es unentschieden
            println!("Unentschieden!");
            break;
        }
    }

    end_screen()
}

pub fn end_screen() {
    println!("Nochmal Spielen?");
    println!("j/N");

    let mut wieder_spielen = String::new();

    io::stdin()
        .read_line(&mut wieder_spielen)
        .expect("Could not read line");

    if wieder_spielen.trim().to_lowercase() == "j" {
        // .trim() entfärnt die Whitespaces und die new lines (\n)
        start_screen()
    } else {
        std::process::exit(0)
    }
}
