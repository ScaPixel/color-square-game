use ::rand::Rng;
use macroquad::prelude::*;
use std::env;
use std::time::{Duration, Instant};

struct Tile {
    word: String,
    color: Color,
}

enum GameState {
    Startup { started: Instant },
    Waiting { started: Instant, wait_time: f32 },
    Flash { started: Instant, color: Color },
    Grace { started: Instant },
    Finished,
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Party Memory Game".to_string(),
        fullscreen: true,
        ..Default::default()
    }
}

fn parse_color(hex: &str) -> Color {
    let hex = hex.trim_start_matches('#');
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(255);
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(255);
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(255);
    Color::from_rgba(r, g, b, 255)
}

fn parse_args() -> (Vec<Tile>, usize, f32, f32, f32, bool) {
    let args: Vec<String> = env::args().skip(1).collect();

    // Defaults
    let mut rounds = 10;
    let mut min_wait = 2.0;
    let mut max_wait = 5.0;
    let mut grace = 5.0;
    let debug_mode = args.contains(&"--debug".to_string());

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

    (tiles, rounds, min_wait, max_wait, grace, debug_mode)
}

#[macroquad::main(window_conf)]
async fn main() {
    let (tiles, mut total_rounds, min_wait, max_wait, grace, debug_mode) = parse_args();
    let mut rng = ::rand::thread_rng();

    let mut state = GameState::Startup {
        started: Instant::now(),
    };
    let mut round = 0;
    let mut debug_text = String::new();

    loop {
        if is_key_pressed(KeyCode::Escape) {
            std::process::exit(0);
        }

        if is_key_pressed(KeyCode::A) {
            total_rounds += 1;
        }

        clear_background(BLACK);

        let show_words = round < total_rounds / 2;

        match &mut state {
            GameState::Startup { started } => {
                draw_grid(&tiles, true);
                debug_text = format!(
                    "State: Startup\nTime elapsed: {:.2}s",
                    started.elapsed().as_secs_f32()
                );

                if started.elapsed() >= Duration::from_secs(10) {
                    let wait = rng.gen_range(min_wait..max_wait);
                    state = GameState::Waiting {
                        started: Instant::now(),
                        wait_time: wait,
                    };
                }
            }

            GameState::Waiting { started, wait_time } => {
                draw_grid(&tiles, show_words);
                debug_text = format!(
                    "State: Waiting\nElapsed: {:.2}s / {:.2}s\nRound: {}/{}",
                    started.elapsed().as_secs_f32(),
                    *wait_time,
                    round + 1,
                    total_rounds
                );

                if started.elapsed().as_secs_f32() >= *wait_time {
                    let tile = &tiles[rng.gen_range(0..tiles.len())];
                    state = GameState::Flash {
                        started: Instant::now(),
                        color: tile.color,
                    };
                }
            }

            GameState::Flash { started, color } => {
                clear_background(*color);
                debug_text = format!(
                    "State: Flash\nElapsed: {:.2}s",
                    started.elapsed().as_secs_f32()
                );

                if started.elapsed() >= Duration::from_secs(5) {
                    round += 1;
                    if round >= total_rounds {
                        state = GameState::Finished;
                    } else {
                        state = GameState::Grace {
                            started: Instant::now(),
                        }
                    };
                }
            }

            GameState::Grace { started } => {
                draw_grid(&tiles, show_words);
                debug_text = format!(
                    "State: Grace\nElapsed: {:.2}s\nRound: {}/{}",
                    started.elapsed().as_secs_f32(),
                    round + 1,
                    total_rounds
                );

                if started.elapsed() >= Duration::from_secs_f32(grace) {
                    let wait = rng.gen_range(min_wait..max_wait);
                    state = GameState::Waiting {
                        started: Instant::now(),
                        wait_time: wait,
                    };
                }
            }

            GameState::Finished => {
                draw_text("Game Over!", 50.0, 100.0, 60.0, WHITE);
            }
        }

        if debug_mode {
            // Draw semi-transparent background
            draw_rectangle(10.0, 10.0, 250.0, 120.0, Color::new(0.0, 0.0, 0.0, 0.6));
            // Draw debug text
            draw_text(&debug_text, 20.0, 30.0, 20.0, WHITE);
        }

        next_frame().await;
    }
}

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
