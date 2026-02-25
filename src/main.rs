// use ::rand::Rng;
// use macroquad::prelude::*;
// use std::env;
// use std::time::{Duration, Instant};

// struct Tile {
//     word: String,
//     color: Color,
// }

// enum GameState {
//     Startup { started: Instant },
//     Waiting { started: Instant, wait_time: f32 },
//     Flash { started: Instant, color: Color },
//     Grace { started: Instant },
//     Finished,
// }

// fn window_conf() -> Conf {
//     Conf {
//         window_title: "Party Memory Game".to_string(),
//         fullscreen: true,
//         ..Default::default()
//     }
// }

// fn parse_color(hex: &str) -> Color {
//     let hex = hex.trim_start_matches('#');
//     let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(255);
//     let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(255);
//     let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(255);
//     Color::from_rgba(r, g, b, 255)
// }

// fn parse_args() -> (Vec<Tile>, usize, f32, f32, f32, bool, bool) {
//     let args: Vec<String> = env::args().skip(1).collect();

//     // Defaults
//     let mut rounds = 10;
//     let mut min_wait = 2.0;
//     let mut max_wait = 5.0;
//     let mut grace = 5.0;
//     let debug_mode = args.contains(&"--debug".to_string());
//     let manual_mode = args.contains(&"--manual".to_string());

//     let mut tiles = Vec::new();

//     for arg in args {
//         if arg.starts_with("--rounds=") {
//             rounds = arg[9..].parse().unwrap_or(rounds);
//         } else if arg.starts_with("--min=") {
//             min_wait = arg[6..].parse::<f32>().unwrap_or(min_wait);
//         } else if arg.starts_with("--max=") {
//             max_wait = arg[6..].parse::<f32>().unwrap_or(max_wait);
//         } else if arg.starts_with("--grace=") {
//             grace = arg[8..].parse::<f32>().unwrap_or(grace);
//         } else if arg.contains(':') {
//             let parts: Vec<&str> = arg.split(':').collect();
//             if parts.len() == 2 {
//                 tiles.push(Tile {
//                     word: parts[0].into(),
//                     color: parse_color(parts[1]),
//                 });
//             }
//         }
//     }

//     if tiles.is_empty() {
//         tiles.push(Tile {
//             word: "Red".into(),
//             color: RED,
//         });
//         tiles.push(Tile {
//             word: "Green".into(),
//             color: GREEN,
//         });
//         tiles.push(Tile {
//             word: "Blue".into(),
//             color: BLUE,
//         });
//         tiles.push(Tile {
//             word: "Yellow".into(),
//             color: YELLOW,
//         });
//     }

//     (tiles, rounds, min_wait, max_wait, grace, debug_mode, manual_mode)
// }

// #[macroquad::main(window_conf)]
// async fn main() {
//     let (tiles, mut total_rounds, min_wait, max_wait, grace, debug_mode, manual_mode) = parse_args();
//     let mut rng = ::rand::thread_rng();

//     let mut state = GameState::Startup {
//         started: Instant::now(),
//     };
//     let mut round = 0;
//     let mut debug_text = String::new();

//     loop {
//         if is_key_pressed(KeyCode::Escape) {
//             std::process::exit(0);
//         }

//         if is_key_pressed(KeyCode::A) {
//             total_rounds += 1;
//         }

//         clear_background(BLACK);

//         let show_words = round < total_rounds / 2;

//         match &mut state {
//             GameState::Startup { started } => {
//                 draw_grid(&tiles, true);
//                 debug_text = format!(
//                     "State: Startup\nTime elapsed: {:.2}s",
//                     started.elapsed().as_secs_f32()
//                 );

//                 if started.elapsed() >= Duration::from_secs(10) {
//                     let wait = rng.gen_range(min_wait..max_wait);
//                     state = GameState::Waiting {
//                         started: Instant::now(),
//                         wait_time: wait,
//                     };
//                 }
//             }

//             GameState::Waiting { started, wait_time } => {
//                 draw_grid(&tiles, show_words);
//                 debug_text = format!(
//                     "State: Waiting\nElapsed: {:.2}s / {:.2}s\nRound: {}/{}",
//                     started.elapsed().as_secs_f32(),
//                     *wait_time,
//                     round + 1,
//                     total_rounds
//                 );

//                 if started.elapsed().as_secs_f32() >= *wait_time {
//                     let tile = &tiles[rng.gen_range(0..tiles.len())];
//                     state = GameState::Flash {
//                         started: Instant::now(),
//                         color: tile.color,
//                     };
//                 }
//             }

//             GameState::Flash { started, color } => {
//                 clear_background(*color);
//                 debug_text = format!(
//                     "State: Flash\nElapsed: {:.2}s",
//                     started.elapsed().as_secs_f32()
//                 );

//                 if started.elapsed() >= Duration::from_secs(5) {
//                     round += 1;
//                     if round >= total_rounds {
//                         state = GameState::Finished;
//                     } else {
//                         state = GameState::Grace {
//                             started: Instant::now(),
//                         }
//                     };
//                 }
//             }

//             GameState::Grace { started } => {
//                 draw_grid(&tiles, show_words);
//                 debug_text = format!(
//                     "State: Grace\nElapsed: {:.2}s\nRound: {}/{}",
//                     started.elapsed().as_secs_f32(),
//                     round + 1,
//                     total_rounds
//                 );

//                 if started.elapsed() >= Duration::from_secs_f32(grace) {
//                     let wait = rng.gen_range(min_wait..max_wait);
//                     state = GameState::Waiting {
//                         started: Instant::now(),
//                         wait_time: wait,
//                     };
//                 }
//             }

//             GameState::Finished => {
//                 draw_text("Game Over!", 50.0, 100.0, 60.0, WHITE);
//             }
//         }

//         if debug_mode {
//             // Draw semi-transparent background
//             draw_rectangle(10.0, 10.0, 250.0, 120.0, Color::new(0.0, 0.0, 0.0, 0.6));
//             // Draw debug text
//             draw_text(&debug_text, 20.0, 30.0, 20.0, WHITE);
//         }

//         next_frame().await;
//     }
// }

// fn draw_grid(tiles: &Vec<Tile>, show_words: bool) {
//     let count = tiles.len();
//     let cols = (count as f32).sqrt().ceil() as usize;
//     let rows = ((count as f32) / cols as f32).ceil() as usize;

//     let tile_w = screen_width() / cols as f32;
//     let tile_h = screen_height() / rows as f32;

//     for (i, tile) in tiles.iter().enumerate() {
//         let col = i % cols;
//         let row = i / cols;

//         let x = col as f32 * tile_w;
//         let y = row as f32 * tile_h;

//         draw_rectangle(x, y, tile_w, tile_h, tile.color);

//         if show_words {
//             let text_dim = measure_text(&tile.word, None, 50, 1.0);
//             draw_text(
//                 &tile.word,
//                 x + tile_w / 2.0 - text_dim.width / 2.0,
//                 y + tile_h / 2.0 + text_dim.height / 2.0,
//                 50.0,
//                 BLACK,
//             );
//         }
//     }
// }


use macroquad::prelude::*;
use ::rand::Rng;
use std::env;
use std::time::Instant;

// --- Tile ---
struct Tile {
    word: String,
    color: Color,
}

// --- Game Settings ---
struct GameSettings {
    tiles: Vec<Tile>,
    total_rounds: usize,
    min_wait: f32,
    max_wait: f32,
    grace_period: f32,
}

// --- Mode ---
enum Mode {
    Manual,
    Auto,
}

// --- Auto Mode State ---
enum AutoState {
    Startup { started: Instant },
    Waiting { started: Instant, wait_time: f32 },
    Flash { started: Instant, color: Color },
    Grace { started: Instant },
    Finished,
}

// --- Overall Game State ---
struct GameState {
    mode: Mode,
    round: usize,
    state: AutoState,
    flash_tile: Option<usize>, // for manual flashes
    flash_start: Option<Instant>,
    show_words: bool,
}

#[macroquad::main("Hybrid Party Game")]
async fn main() {
    // --- Parse arguments ---
    // (tiles, rounds, min_wait, max_wait, grace, debug_mode, manual_start)
    let (tiles, rounds, min_wait, max_wait, grace, debug_mode, manual_start) = parse_args();

    // --- Initialize settings ---
    let mut settings = GameSettings {
        tiles,
        total_rounds: rounds,
        min_wait,
        max_wait,
        grace_period: grace,
    };

    // --- Initialize game state ---
    let mut game_state = GameState {
        mode: if manual_start { Mode::Manual } else { Mode::Auto },
        round: 0,
        state: AutoState::Startup { started: Instant::now() },
        flash_tile: None,
        flash_start: None,
        show_words: true,
    };

    let mut rng = ::rand::thread_rng();

    loop {
        clear_background(BLACK);

        // --- Quit ---
        if is_key_pressed(KeyCode::Escape) {
            std::process::exit(0);
        }

        // --- Toggle manual/auto ---
        if is_key_pressed(KeyCode::M) {
            match game_state.mode {
                Mode::Manual => {
                    game_state.mode = Mode::Auto;
                    game_state.state = AutoState::Startup { started: Instant::now() };
                }
                Mode::Auto => {
                    game_state.mode = Mode::Manual;
                }
            }
        }

        // --- Add extra round dynamically ---
        if is_key_pressed(KeyCode::A) && matches!(game_state.mode, Mode::Auto) {
            settings.total_rounds += 1;
        }

        // === Manual Mode ===
        if matches!(game_state.mode, Mode::Manual) {
            if is_key_pressed(KeyCode::Space) {
                game_state.show_words = !game_state.show_words;
            }

            if is_key_pressed(KeyCode::Enter) && game_state.flash_tile.is_none() {
                let index = rng.gen_range(0..settings.tiles.len());
                game_state.flash_tile = Some(index);
                game_state.flash_start = Some(Instant::now());
            }

            if let Some(tile_index) = game_state.flash_tile {
                if let Some(start) = game_state.flash_start {
                    if start.elapsed().as_secs_f32() < 5.0 {
                        clear_background(settings.tiles[tile_index].color);
                    } else {
                        game_state.flash_tile = None;
                        game_state.flash_start = None;
                    }
                }
            } else {
                draw_grid(&settings.tiles, game_state.show_words);
            }
        }

        // === Auto Mode ===
        if matches!(game_state.mode, Mode::Auto) {
            match &mut game_state.state {
                AutoState::Startup { started } => {
                    draw_grid(&settings.tiles, game_state.show_words);
                    if started.elapsed().as_secs_f32() >= 10.0 {
                        let wait = rng.gen_range(settings.min_wait..settings.max_wait);
                        game_state.state = AutoState::Waiting { started: Instant::now(), wait_time: wait };
                    }
                }
                AutoState::Waiting { started, wait_time } => {
                    draw_grid(&settings.tiles, game_state.show_words);
                    if started.elapsed().as_secs_f32() >= *wait_time {
                        let tile_index = rng.gen_range(0..settings.tiles.len());
                        game_state.state = AutoState::Flash { started: Instant::now(), color: settings.tiles[tile_index].color };
                    }
                }
                AutoState::Flash { started, color } => {
                    clear_background(*color);
                    if started.elapsed().as_secs_f32() >= 5.0 {
                        game_state.state = AutoState::Grace { started: Instant::now() };
                    }
                }
                AutoState::Grace { started } => {
                    draw_grid(&settings.tiles, game_state.show_words);
                    if started.elapsed().as_secs_f32() >= settings.grace_period {
                        game_state.round += 1;
                        if game_state.round >= settings.total_rounds {
                            game_state.state = AutoState::Finished;
                        } else {
                            let wait = rng.gen_range(settings.min_wait..settings.max_wait);
                            game_state.state = AutoState::Waiting { started: Instant::now(), wait_time: wait };
                        }
                    }
                }
                AutoState::Finished => {
                    draw_text("Game Over!", 50.0, 100.0, 60.0, WHITE);
                }
            }
        }

        // --- Draw corner mode indicator ---
        draw_mode_indicator(&game_state);

        // --- Debug overlay ---
        if debug_mode {
            draw_debug(&game_state);
        }

        next_frame().await;
    }
}

fn parse_args() -> (Vec<Tile>, usize, f32, f32, f32, bool, bool) {
    let args: Vec<String> = env::args().skip(1).collect();

    // Defaults
    let mut rounds = 10;
    let mut min_wait = 2.0;
    let mut max_wait = 5.0;
    let mut grace = 5.0;
    let debug_mode = args.contains(&"--debug".to_string());
    let manual_mode = args.contains(&"--manual".to_string());

    let mut tiles = Vec::new();

    for arg in args {
        if arg.starts_with("--rounds=") {
            rounds = arg[9..].parse().unwrap_or(rounds);
        } else if arg.starts_with("--min=") {
            min_wait = arg[6..].parse::<f32>().unwrap_or(min_wait);
        } else if arg.starts_with("--max=") {
            max_wait = arg[6..].parse::<f32>().unwrap_or(max_wait);
        } else if arg.starts_with("--grace=") {
            grace = arg[8..].parse::<f32>().unwrap_or(grace);
        } else if arg.contains(':') {
            let parts: Vec<&str> = arg.split(':').collect();
            if parts.len() == 2 {
                tiles.push(Tile {
                    word: parts[0].into(),
                    color: parse_color(parts[1]),
                });
            }
        }
    }

    if tiles.is_empty() {
        tiles.push(Tile {
            word: "Red".into(),
            color: RED,
        });
        tiles.push(Tile {
            word: "Green".into(),
            color: GREEN,
        });
        tiles.push(Tile {
            word: "Blue".into(),
            color: BLUE,
        });
        tiles.push(Tile {
            word: "Yellow".into(),
            color: YELLOW,
        });
    }

    (tiles, rounds, min_wait, max_wait, grace, debug_mode, manual_mode)
}

// --- Draw the main grid ---
fn draw_grid(tiles: &Vec<Tile>, show_words: bool) {
    let count = tiles.len();
    let cols = (count as f32).sqrt().ceil() as usize;
    let rows = ((count as f32) / cols as f32).ceil() as usize;

    let tile_w = screen_width() / cols as f32;
    let tile_h = screen_height() / rows as f32;

    for (i, tile) in tiles.iter().enumerate() {
        let col = i % cols;
        let row = i / cols;

        let x = col as f32 * tile_w;
        let y = row as f32 * tile_h;

        draw_rectangle(x, y, tile_w, tile_h, tile.color);

        if show_words {
            let text_dim = measure_text(&tile.word, None, 50, 1.0);
            draw_text(
                &tile.word,
                x + tile_w / 2.0 - text_dim.width / 2.0,
                y + tile_h / 2.0 + text_dim.height / 2.0,
                50.0,
                BLACK,
            );
        }
    }
}

// --- Debug overlay ---
fn draw_debug(game_state: &GameState) {
    let mode_str = match game_state.mode {
        Mode::Manual => "Manual",
        Mode::Auto => "Auto",
    };
    let flash_str = if game_state.flash_tile.is_some() { "Flashing" } else { "Idle" };
    let round_str = format!("Round: {}", game_state.round + 1);

    draw_rectangle(10.0, 10.0, 300.0, 80.0, Color::new(0.0, 0.0, 0.0, 0.6));
    draw_text(
        &format!("Mode: {}\nState: {}\n{}\nWords: {}", mode_str, flash_str, round_str, game_state.show_words),
        20.0, 35.0, 20.0, WHITE,
    );
}

// --- Corner mode indicator ---
fn draw_mode_indicator(game_state: &GameState) {
    let color = match game_state.mode {
        Mode::Auto => GREEN,
        Mode::Manual => RED,
    };

    // Top-left
    draw_triangle(vec2(10.0, 10.0), vec2(30.0, 10.0), vec2(10.0, 30.0), color);
    // Top-right
    draw_triangle(vec2(screen_width() - 10.0, 10.0),
                  vec2(screen_width() - 30.0, 10.0),
                  vec2(screen_width() - 10.0, 30.0), color);
    // Bottom-left
    draw_triangle(vec2(10.0, screen_height() - 10.0),
                  vec2(30.0, screen_height() - 10.0),
                  vec2(10.0, screen_height() - 30.0), color);
    // Bottom-right
    draw_triangle(vec2(screen_width() - 10.0, screen_height() - 10.0),
                  vec2(screen_width() - 30.0, screen_height() - 10.0),
                  vec2(screen_width() - 10.0, screen_height() - 30.0), color);
}

fn parse_color(hex: &str) -> Color {
    let hex = hex.trim_start_matches('#');
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(255);
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(255);
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(255);
    Color::from_rgba(r, g, b, 255)
}