use macroquad::prelude::*;
use std::env;
use std::time::{Duration, Instant};

struct Tile {
    word: String,
    color: Color,
}

enum AppState {
    Grid,
    Flash { color: Color, started: Instant },
}

fn parse_color(hex: &str) -> Color {
    let hex = hex.trim_start_matches('#');
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(255);
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(255);
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(255);
    Color::from_rgba(r, g, b, 255)
}

fn parse_args() -> Vec<Tile> {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        println!("Usage: cargo run -- \"Word:#RRGGBB\" \"Word2:#RRGGBB\"");
        std::process::exit(1);
    }

    args.iter()
        .filter_map(|arg| {
            let parts: Vec<&str> = arg.split(':').collect();
            if parts.len() != 2 {
                return None;
            }

            Some(Tile {
                word: parts[0].to_string(),
                color: parse_color(parts[1]),
            })
        })
        .collect()
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Party Grid".to_string(),
        fullscreen: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let tiles = parse_args();
    let mut state = AppState::Grid;
    let mut show_words = true;

    loop {
        if is_key_pressed(KeyCode::Escape) {
            std::process::exit(0);
        }

        if is_key_pressed(KeyCode::Space) {
            show_words = !show_words;
        }

        clear_background(BLACK);

        match &mut state {
            AppState::Grid => {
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

                // Check key presses 0-9
                for key in 0..=9 {
                    let keycode = match key {
                        9 => KeyCode::Key0,
                        0 => KeyCode::Key1,
                        1 => KeyCode::Key2,
                        2 => KeyCode::Key3,
                        3 => KeyCode::Key4,
                        4 => KeyCode::Key5,
                        5 => KeyCode::Key6,
                        6 => KeyCode::Key7,
                        7 => KeyCode::Key8,
                        8 => KeyCode::Key9,
                        _ => continue,
                    };

                    if is_key_pressed(keycode) && key < tiles.len() {
                        state = AppState::Flash {
                            color: tiles[key].color,
                            started: Instant::now(),
                        };
                    }
                }
            }

            AppState::Flash { color, started } => {
                clear_background(*color);

                if started.elapsed() >= Duration::from_secs(5) {
                    state = AppState::Grid;
                }
            }
        }

        next_frame().await;
    }
}
