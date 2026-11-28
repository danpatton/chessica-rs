mod selfplay;

extern crate chessica;

use chessica::board::Board;
use chessica::magic::{find_fancy_bishop_magics, find_fancy_rook_magics};
use chessica::perft::{perft, perft_h, PerftHashEntry};
use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, stdin, stdout};
use std::process::exit;
use std::time::Instant;
use log::LevelFilter;
use simplelog::{CombinedLogger, Config, WriteLogger};
use chessica_engine::uci::UciSession;
use chessica_engine::search::{format_score, Search, TranspositionTable};

const MAX_EVAL_DEPTH: usize = 30;

fn main() {
    let args: Vec<String> = env::args().collect();

    match args.get(1) {
        Some(command) => {
            match command.as_str() {
                "selfplay" => {
                    selfplay::selfplay();
                },
                "bmagics" => {
                    let start = Instant::now();
                    let bishop_magics = find_fancy_bishop_magics(5, 1_000_000);
                    let duration = start.elapsed();
                    println!(
                        "Found {} bishop magics ({:.3} sec)",
                        bishop_magics.len(),
                        duration.as_secs_f32()
                    );
                }
                "rmagics" => {
                    let start = Instant::now();
                    let rook_magics = find_fancy_rook_magics(10, 1_000_000);
                    let duration = start.elapsed();
                    println!(
                        "Found {} rook magics ({:.3} sec)",
                        rook_magics.len(),
                        duration.as_secs_f32()
                    );
                }
                "perft" => {
                    if args.len() < 4 || args.len() > 5 {
                        println!("Usage: perft <max_depth> [-H<hash_bits>] <fen>");
                        exit(-1);
                    }
                    let max_depth: u8 = args.get(2).and_then(|d| d.parse().ok()).unwrap();
                    if max_depth > 7 {
                        println!("Error: max_depth cannot exceed 7");
                        exit(-1);
                    }
                    let arg3 = args.get(3).unwrap();
                    let (fen, mut hash_table) = if arg3.starts_with("-H") {
                        let hash_bits: u8 = arg3[2..].parse().unwrap();
                        if hash_bits > 30 {
                            println!("Error: hash_bits cannot exceed 30");
                            exit(-1);
                        }
                        let fen = args.get(4).unwrap();
                        (fen, Some(vec![PerftHashEntry(0, 0); 1 << hash_bits]))
                    } else {
                        (arg3, None)
                    };
                    let mut board = Board::parse_fen(fen).expect("Invalid fen");
                    // ensure magic bitboards are initialised
                    perft(&mut board, 1);
                    for i in 0..max_depth {
                        let depth = i + 1;
                        let start = Instant::now();
                        let moves = match hash_table.as_mut() {
                            Some(table) => perft_h(&mut board, depth, table),
                            None => perft(&mut board, depth),
                        };
                        let duration = start.elapsed();
                        println!(
                            "perft({:2})= {:12} ( {:.3} sec)",
                            depth,
                            moves,
                            duration.as_secs_f32()
                        );
                    }
                }
                "eval" => {
                    if args.len() != 4 {
                        println!("Usage: eval <max_depth> <fen>");
                        exit(-1);
                    }
                    let max_depth: usize = match args[2].parse() {
                        Ok(d) if (1..=MAX_EVAL_DEPTH).contains(&d) => d,
                        _ => {
                            println!("Error: max_depth must be between 1 and {}", MAX_EVAL_DEPTH);
                            exit(-1);
                        }
                    };
                    let board = Board::parse_fen(&args[3]).expect("Invalid fen");
                    let mut tt = TranspositionTable::new(24);
                    let mut search = Search::new(max_depth);
                    search.search(&board, &mut tt);
                    let score = search.get_score().expect("search should always produce a score");
                    println!("{}", format_score(score, board.side_to_move()));
                }
                _ => {
                    println!("Unknown command: {}", command);
                    exit(-1);
                }
            }
        }
        _ => {
            CombinedLogger::init(
                vec![
                    WriteLogger::new(LevelFilter::Info, Config::default(), File::create("/home/dan/logs/chessica_engine.log").unwrap()),
                ]
            ).unwrap();
            let output = Box::new(BufWriter::new(stdout()));
            let mut uci_session = UciSession::new(output);
            let mut input: Box<dyn BufRead> = Box::new(BufReader::new(stdin()));
            uci_session.run(&mut input);
        }
    }
}
