use rand::prelude::*;
use rand::rngs::ThreadRng;
use shakmaty::{CastlingMode, Chess, Position, fen::Fen};
use std::io::{self, BufRead, Write};

struct ChessEngine {
    board: Chess,
    rng: ThreadRng,
}

impl ChessEngine {
    fn new() -> Self {
        ChessEngine {
            board: Chess::default(),
            rng: rand::rng(),
        }
    }

    fn uci(&self) {
        println!("id name chess-potato-random");
        println!("id author Antoine");
        println!("uciok");
    }

    fn is_ready(&self) {
        println!("readyok");
    }

    fn set_position(&mut self, command: &str) {
        let parts: Vec<&str> = command.split_whitespace().collect();

        if parts.len() < 2 {
            return;
        }

        // Parse position type
        let move_index;
        if parts[1] == "startpos" {
            self.board = Chess::default();
            move_index = 2;
        } else if parts[1] == "fen" {
            // FEN string comes after "fen" keyword
            if parts.len() < 8 {
                println!("info string Invalid FEN string");
                return;
            }

            // Reconstruct FEN string (parts 2-7 typically)
            let fen_str = parts[2..8].join(" ");

            match fen_str.parse::<Fen>() {
                Ok(fen) => match fen.into_position(CastlingMode::Standard) {
                    Ok(pos) => {
                        self.board = pos;
                        move_index = 8;
                    }
                    Err(e) => {
                        println!("info string Failed to parse FEN position: {:?}", e);
                        return;
                    }
                },
                Err(e) => {
                    println!("info string Failed to parse FEN string: {:?}", e);
                    return;
                }
            }
        } else {
            return;
        }

        // Apply moves if present
        if parts.len() > move_index && parts[move_index] == "moves" {
            for move_str in &parts[move_index + 1..] {
                // Parse UCI move string manually
                let legal_moves = self.board.legal_moves();

                // Find the move that matches the UCI string
                let mut found = false;
                for m in &legal_moves {
                    if m.to_uci(CastlingMode::Standard).to_string() == *move_str {
                        self.board = self.board.clone().play(*m).unwrap();
                        found = true;
                        break;
                    }
                }

                if !found {
                    println!("info string Invalid or illegal move: {}", move_str);
                    return;
                }
            }
        }
    }

    fn go(&mut self) {
        let legal_moves = self.board.legal_moves();
        let uci_moves: Vec<String> = legal_moves
            .iter()
            .map(|mv| mv.to_uci(CastlingMode::Standard).to_string())
            .collect();

        if uci_moves.is_empty() {
            println!("info string No legal moves available");
            println!("bestmove (none)");
            return;
        }

        if uci_moves.len() == 1 {
            let only_move = &uci_moves[0];
            println!("info string Only one legal move available: {}", only_move);
            println!("info pv {}", only_move);
            println!("bestmove {}", only_move);
            return;
        }

        println!("info string Legal moves available: {}", uci_moves.len());

        let selected_move = uci_moves.choose(&mut self.rng).unwrap().to_string();

        println!("info pv {}", selected_move);
        println!("bestmove {}", selected_move);
    }

    fn run(&mut self) {
        let stdin = io::stdin();
        let mut handle = stdin.lock();
        let mut line = String::new();

        loop {
            line.clear();

            match handle.read_line(&mut line) {
                Ok(0) => break, // EOF
                Ok(_) => {
                    let command = line.trim();

                    match command {
                        "uci" => self.uci(),
                        "isready" => self.is_ready(),
                        "ucinewgame" => {
                            self.board = Chess::default();
                            println!("info string New game started.");
                        }
                        "quit" | "exit" => break,
                        "ponderhit" => {
                            println!("info string Ponder hit, but not implemented in this engine.");
                        }
                        cmd if cmd.starts_with("position") => self.set_position(cmd),
                        cmd if cmd.starts_with("go") => self.go(),
                        cmd if cmd.starts_with("setoption") => {
                            println!("info string Options not supported in this engine.");
                        }
                        cmd if cmd.starts_with("register") => {
                            println!(
                                "info string Register command received, but not implemented in this engine."
                            );
                        }
                        cmd if cmd.starts_with("debug") => {
                            println!("info string Debug mode not supported in this engine.");
                        }
                        _ if !command.is_empty() => {
                            println!("info string Unknown command: {}", command);
                        }
                        _ => {}
                    }

                    io::stdout().flush().unwrap();
                }
                Err(e) => {
                    eprintln!("Error reading input: {}", e);
                    break;
                }
            }
        }
    }
}

fn main() {
    let mut engine = ChessEngine::new();
    engine.run();
}
