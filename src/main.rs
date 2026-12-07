// Word-snake: a snake game where the snake eats word tokens in order to
// build a sentence. Language versions: English, German, Japanese.
// Built with Rust + macroquad (0.4).
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

const GRID_W: i32 = 20;
const GRID_H: i32 = 20;
const TILE: f32 = 8.0; // nokia pixels per tile
const PX: f32 = 3.0;   // screen pixels per nokia pixel
const CELL: f32 = TILE * PX; // 24 screen px per tile
const BOARD_X: f32 = 20.0;
const BOARD_Y: f32 = 40.0; // room for top score row

// ---------- colors (Nokia LCD / Game Boy palette) ----------
// #9BBC0F #8BAC0F #306230 #0F380F
const LCD_LIGHT: Color = Color { r: 155.0 / 255.0, g: 188.0 / 255.0, b: 15.0 / 255.0, a: 1.0 };  // #9BBC0F bg
const LCD_MID: Color = Color { r: 139.0 / 255.0, g: 172.0 / 255.0, b: 15.0 / 255.0, a: 1.0 };    // #8BAC0F grid
const LCD_DARK: Color = Color { r: 48.0 / 255.0, g: 98.0 / 255.0, b: 48.0 / 255.0, a: 1.0 };     // #306230
const LCD_DARKEST: Color = Color { r: 15.0 / 255.0, g: 56.0 / 255.0, b: 15.0 / 255.0, a: 1.0 };  // #0F380F snake/fg

const BG: Color = LCD_LIGHT;

// ---------- tiny 5x7 dotted font (glyphs for digits, A-Z, space, colon, dash, brackets, < >) ----------
fn glyph_5x7(ch: char) -> [u8; 7] {
    // each row is 5 bits, MSB on left (bit 4)
    match ch {
        '0' => [0b01110,0b10001,0b10011,0b10101,0b11001,0b10001,0b01110],
        '1' => [0b00100,0b01100,0b00100,0b00100,0b00100,0b00100,0b01110],
        '2' => [0b01110,0b10001,0b00001,0b00010,0b00100,0b01000,0b11111],
        '3' => [0b11110,0b00001,0b00001,0b01110,0b00001,0b00001,0b11110],
        '4' => [0b00010,0b00110,0b01010,0b10010,0b11111,0b00010,0b00010],
        '5' => [0b11111,0b10000,0b11110,0b00001,0b00001,0b10001,0b01110],
        '6' => [0b00110,0b01000,0b10000,0b11110,0b10001,0b10001,0b01110],
        '7' => [0b11111,0b00001,0b00010,0b00100,0b01000,0b01000,0b01000],
        '8' => [0b01110,0b10001,0b10001,0b01110,0b10001,0b10001,0b01110],
        '9' => [0b01110,0b10001,0b10001,0b01111,0b00001,0b00010,0b01100],
        'A' => [0b01110,0b10001,0b10001,0b11111,0b10001,0b10001,0b10001],
        'B' => [0b11110,0b10001,0b10001,0b11110,0b10001,0b10001,0b11110],
        'C' => [0b01110,0b10001,0b10000,0b10000,0b10000,0b10001,0b01110],
        'D' => [0b11100,0b10010,0b10001,0b10001,0b10001,0b10010,0b11100],
        'E' => [0b11111,0b10000,0b10000,0b11110,0b10000,0b10000,0b11111],
        'F' => [0b11111,0b10000,0b10000,0b11110,0b10000,0b10000,0b10000],
        'G' => [0b01110,0b10001,0b10000,0b10111,0b10001,0b10001,0b01110],
        'H' => [0b10001,0b10001,0b10001,0b11111,0b10001,0b10001,0b10001],
        'I' => [0b01110,0b00100,0b00100,0b00100,0b00100,0b00100,0b01110],
        'J' => [0b00111,0b00010,0b00010,0b00010,0b00010,0b10010,0b01100],
        'K' => [0b10001,0b10010,0b10100,0b11000,0b10100,0b10010,0b10001],
        'L' => [0b10000,0b10000,0b10000,0b10000,0b10000,0b10000,0b11111],
        'M' => [0b10001,0b11011,0b10101,0b10101,0b10001,0b10001,0b10001],
        'N' => [0b10001,0b11001,0b10101,0b10011,0b10001,0b10001,0b10001],
        'O' => [0b01110,0b10001,0b10001,0b10001,0b10001,0b10001,0b01110],
        'P' => [0b11110,0b10001,0b10001,0b11110,0b10000,0b10000,0b10000],
        'Q' => [0b01110,0b10001,0b10001,0b10001,0b10101,0b10010,0b01101],
        'R' => [0b11110,0b10001,0b10001,0b11110,0b10100,0b10010,0b10001],
        'S' => [0b01111,0b10000,0b10000,0b01110,0b00001,0b00001,0b11110],
        'T' => [0b11111,0b00100,0b00100,0b00100,0b00100,0b00100,0b00100],
        'U' => [0b10001,0b10001,0b10001,0b10001,0b10001,0b10001,0b01110],
        'V' => [0b10001,0b10001,0b10001,0b10001,0b10001,0b01010,0b00100],
        'W' => [0b10001,0b10001,0b10001,0b10101,0b10101,0b10101,0b01010],
        'X' => [0b10001,0b10001,0b01010,0b00100,0b01010,0b10001,0b10001],
        'Y' => [0b10001,0b10001,0b01010,0b00100,0b00100,0b00100,0b00100],
        'Z' => [0b11111,0b00001,0b00010,0b00100,0b01000,0b10000,0b11111],
        ':' => [0b00000,0b00100,0b00100,0b00000,0b00100,0b00100,0b00000],
        '-' => [0b00000,0b00000,0b00000,0b11111,0b00000,0b00000,0b00000],
        '[' => [0b01110,0b01000,0b01000,0b01000,0b01000,0b01000,0b01110],
        ']' => [0b01110,0b00010,0b00010,0b00010,0b00010,0b00010,0b01110],
        '<' => [0b00010,0b00100,0b01000,0b10000,0b01000,0b00100,0b00010],
        '>' => [0b01000,0b00100,0b00010,0b00001,0b00010,0b00100,0b01000],
        ' ' => [0b00000,0b00000,0b00000,0b00000,0b00000,0b00000,0b00000],
        _ => [0b00000,0b00000,0b00000,0b00000,0b00000,0b00000,0b00000],
    }
}

fn has_dot_glyph(ch: char) -> bool {
    matches!(ch.to_ascii_uppercase(), '0'..='9'|'A'..='Z'|':'|'-'|'['|']'|'<'|'>'|' ')
}

fn draw_dot_text(text: &str, x: f32, y: f32, scale: f32, color: Color) {
    // 5x7 dotted font, 1px gap between chars; fallback to built-in font for unsupported chars
    if text.chars().any(|c| !has_dot_glyph(c)) {
        draw_text(text, x, y + 7.0 * scale, 7.0 * scale + 4.0, color);
        return;
    }
    let mut cx = x;
    for ch in text.chars() {
        let g = glyph_5x7(ch.to_ascii_uppercase());
        for (row, bits) in g.iter().enumerate() {
            for col in 0..5 {
                if (bits >> (4 - col)) & 1 == 1 {
                    draw_rectangle(cx + col as f32 * scale, y + row as f32 * scale, scale, scale, color);
                }
            }
        }
        cx += 6.0 * scale; // 5px glyph + 1px gap
    }
}

fn dot_text_width(text: &str, scale: f32) -> f32 {
    if text.is_empty() { return 0.0; }
    text.chars().count() as f32 * 6.0 * scale - scale
}

fn draw_nokia_grid() {
    // faint 1px grid in LCD_MID across the board
    for gx in 0..=GRID_W {
        let x = BOARD_X + gx as f32 * CELL;
        draw_line(x, BOARD_Y, x, BOARD_Y + GRID_H as f32 * CELL, 1.0, LCD_MID);
    }
    for gy in 0..=GRID_H {
        let y = BOARD_Y + gy as f32 * CELL;
        draw_line(BOARD_X, y, BOARD_X + GRID_W as f32 * CELL, y, 1.0, LCD_MID);
    }
}

fn draw_snake_block(cell: (f32, f32), color: Color, cut_tl: bool, cut_tr: bool, cut_bl: bool, cut_br: bool) {
    // solid block filling a tile, with optional 1px corner cuts (rounded look)
    let x = BOARD_X + cell.0 * CELL;
    let y = BOARD_Y + cell.1 * CELL;
    let s = CELL;
    let p = PX; // 1 "nokia pixel" = PX screen pixels
    // main body
    draw_rectangle(x, y, s, s, color);
    // cut corners by painting bg
    if cut_tl { draw_rectangle(x, y, p, p, BG); }
    if cut_tr { draw_rectangle(x + s - p, y, p, p, BG); }
    if cut_bl { draw_rectangle(x, y + s - p, p, p, BG); }
    if cut_br { draw_rectangle(x + s - p, y + s - p, p, p, BG); }
}

fn draw_snake_segment(cell: (f32, f32), color: Color, width_px: f32) {
    // tapered segment: width_px in nokia pixels (8 full, 6 mid, 4 small), centered
    let x = BOARD_X + cell.0 * CELL;
    let y = BOARD_Y + cell.1 * CELL;
    let s = CELL;
    let inset = (TILE - width_px) / 2.0 * PX;
    // rounded corners: cut 1px at the outer corners of the inset rect
    let rx = x + inset;
    let ry = y + inset;
    let rw = s - inset * 2.0;
    let rh = s - inset * 2.0;
    draw_rectangle(rx, ry, rw, rh, color);
    let p = PX;
    // corner cuts on the inset block
    draw_rectangle(rx, ry, p, p, BG);
    draw_rectangle(rx + rw - p, ry, p, p, BG);
    draw_rectangle(rx, ry + rh - p, p, p, BG);
    draw_rectangle(rx + rw - p, ry + rh - p, p, p, BG);
}

fn draw_snake_head(cell: (f32, f32), dir: (f32, f32), color: Color) {
    let x = BOARD_X + cell.0 * CELL;
    let y = BOARD_Y + cell.1 * CELL;
    let s = CELL;
    let p = PX;
    draw_rectangle(x, y, s, s, color);
    // round 4 corners
    draw_rectangle(x, y, p, p, BG);
    draw_rectangle(x + s - p, y, p, p, BG);
    draw_rectangle(x, y + s - p, p, p, BG);
    draw_rectangle(x + s - p, y + s - p, p, p, BG);
    // eyes: 2x2 (nokia px) in background color, placed based on direction
    // place eyes in the front half
    let (e1x, e1y, e2x, e2y) = if dir == (1.0, 0.0) {
        // facing right: eyes on right side, top and bottom
        (4.0, 1.0, 4.0, 5.0)
    } else if dir == (-1.0, 0.0) {
        (2.0, 1.0, 2.0, 5.0)
    } else if dir == (0.0, -1.0) {
        (1.0, 1.0, 5.0, 1.0)
    } else {
        // facing down (or default)
        (1.0, 5.0, 5.0, 5.0)
    };
    draw_rectangle(x + e1x * p, y + e1y * p, 2.0 * p, 2.0 * p, BG);
    draw_rectangle(x + e2x * p, y + e2y * p, 2.0 * p, 2.0 * p, BG);
}

fn draw_food_cross(cell: (i32, i32), frame: usize, color: Color) {
    // 4x4 cross/plus shape centered in 8x8 tile, blinks between 2 frames
    // frame 0: plus; frame 1: slightly offset/alternate (blink)
    let x = BOARD_X + cell.0 as f32 * CELL;
    let y = BOARD_Y + cell.1 as f32 * CELL;
    let p = PX;
    if frame % 2 == 0 {
        // plus: vertical bar (2 wide x 4 tall) + horizontal bar (4 wide x 2 tall) centered
        // center in 8x8: offset 2,2
        draw_rectangle(x + 3.0 * p, y + 2.0 * p, 2.0 * p, 4.0 * p, color);
        draw_rectangle(x + 2.0 * p, y + 3.0 * p, 4.0 * p, 2.0 * p, color);
    } else {
        // blink frame: hollow/smaller cross (just the center 2x2 + tips)
        draw_rectangle(x + 3.0 * p, y + 3.0 * p, 2.0 * p, 2.0 * p, color);
        draw_rectangle(x + 3.0 * p, y + 1.0 * p, 2.0 * p, 1.0 * p, color);
        draw_rectangle(x + 3.0 * p, y + 6.0 * p, 2.0 * p, 1.0 * p, color);
        draw_rectangle(x + 1.0 * p, y + 3.0 * p, 1.0 * p, 2.0 * p, color);
        draw_rectangle(x + 6.0 * p, y + 3.0 * p, 1.0 * p, 2.0 * p, color);
    }
}

// ---------- language data ----------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Lang {
    English,
    German,
    Japanese,
}

fn lang_index(lang: Lang) -> usize {
    match lang {
        Lang::English => 0,
        Lang::German => 1,
        Lang::Japanese => 2,
    }
}
fn lang_from_index(i: usize) -> Lang {
    match i {
        1 => Lang::German,
        2 => Lang::Japanese,
        _ => Lang::English,
    }
}
fn lang_name(lang: Lang) -> &'static str {
    match lang {
        Lang::English => "English",
        Lang::German => "German",
        Lang::Japanese => "Japanese",
    }
}

fn sentences(lang: Lang) -> Vec<Vec<String>> {
    match lang {
        Lang::English => vec![
            vec!["the".into(), "cat".into(), "sat".into(), "on".into(), "the".into(), "mat".into()],
            vec!["a".into(), "dog".into(), "ran".into(), "in".into(), "the".into(), "park".into()],
        ],
        Lang::German => vec![
            vec!["die".into(), "Katze".into(), "sitzt".into(), "auf".into(), "der".into(), "Matte".into()],
            vec!["ein".into(), "Hund".into(), "lief".into(), "im".into(), "Park".into()],
        ],
        Lang::Japanese => vec![
            vec!["猫".into(), "が".into(), "座る".into()],
            vec!["犬".into(), "が".into(), "走る".into()],
        ],
    }
}

fn fallback_pool(lang: Lang) -> Vec<String> {
    match lang {
        Lang::English => vec!["sun".into(), "moon".into(), "star".into(), "tree".into(), "fish".into()],
        Lang::German => vec!["Sonne".into(), "Mond".into(), "Stern".into(), "Baum".into(), "Fisch".into()],
        Lang::Japanese => vec!["太陽".into(), "月".into(), "星".into(), "木".into(), "魚".into()],
    }
}

fn token_width(word: &str) -> i32 {
    // width in tiles; keep words readable on 8px-tile grid
    let chars = word.chars().count() as i32;
    // each char roughly 4px wide in our tiny font => chars*4 px => ceil(chars*4/8) tiles, min 2
    ((chars * 4 + 7) / 8).max(2)
}

// ---------- settings ----------

#[derive(Serialize, Deserialize, Clone)]
struct Settings {
    lang: usize,
    speed: usize,
    sound: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self { lang: 0, speed: 1, sound: false }
    }
}
fn load_settings() -> Settings {
    std::fs::read_to_string("word_snake_settings.json")
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}
fn save_settings(s: &Settings) {
    if let Ok(txt) = serde_json::to_string_pretty(s) {
        let _ = std::fs::write("word_snake_settings.json", txt);
    }
}
fn load_seen() -> bool {
    std::path::Path::new("word_snake_seen.txt").exists()
}
fn save_seen() {
    let _ = std::fs::write("word_snake_seen.txt", "");
}

// ---------- screens ----------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Screen {
    Title,
    HowToPlay,
    Playing,
    Complete,
    Settings,
}

// ---------- game ----------

struct Game {
    screen: Screen,
    settings: Settings,
    seen_tutorial: bool,
    tutorial_overlay: bool,
    mouse: (f32, f32),

    lang: Lang,
    sentences: Vec<Vec<String>>,
    sentence_index: usize,
    words: Vec<String>,
    word_index: usize,
    snake: Vec<(f32, f32)>,
    dir: (f32, f32),
    // (sentence word index, cells occupied)
    word_tokens: Vec<(usize, Vec<(i32, i32)>)>,
    decoys: Vec<(String, Vec<(i32, i32)>)>,
    score: i32,
    started: bool,
    last_step: f64,
    completed: bool,
    feedback: Option<String>,
    feedback_until: f64,
    crash_hint: bool,
}

impl Game {
    fn new() -> Self {
        let settings = load_settings();
        let lang = lang_from_index(settings.lang);
        let sentences = sentences(lang);
        let words = sentences[0].clone();
        let seen = load_seen();
        let mut g = Game {
            screen: Screen::Title,
            settings,
            seen_tutorial: seen,
            tutorial_overlay: false,
            mouse: (0.0, 0.0),

            lang,
            sentences,
            sentence_index: 0,
            words,
            word_index: 0,
            snake: vec![(5.0, 5.0), (4.0, 5.0), (3.0, 5.0)],
            dir: (1.0, 0.0),
            word_tokens: Vec::new(),
            decoys: Vec::new(),
            score: 0,
            started: false,
            last_step: 0.0,
            completed: false,
            feedback: None,
            feedback_until: 0.0,
            crash_hint: false,
        };
        g.spawn_board();
        g
    }

    fn step_interval(&self) -> f64 {
        match self.settings.speed {
            0 => 0.45,
            2 => 0.18,
            _ => 0.3,
        }
    }
    fn settings_lang(&self) -> Lang {
        lang_from_index(self.settings.lang)
    }

    fn reset_snake(&mut self) {
        self.snake = vec![(5.0, 5.0), (4.0, 5.0), (3.0, 5.0)];
        self.dir = (1.0, 0.0);
        self.started = false;
        self.last_step = 0.0;
    }

    fn start_play(&mut self) {
        self.lang = self.settings_lang();
        self.sentences = sentences(self.lang);
        self.sentence_index = 0;
        self.words = self.sentences[0].clone();
        self.word_index = 0;
        self.completed = false;
        self.score = 0;
        self.reset_snake();
        self.spawn_board();
        self.feedback = None;
        self.feedback_until = 0.0;
        self.crash_hint = false;
        self.screen = Screen::Playing;
        self.tutorial_overlay = !self.seen_tutorial;
    }

    fn occupied_cells(&self) -> Vec<(i32, i32)> {
        let mut occ = self.snake.iter().map(|c| (c.0 as i32, c.1 as i32)).collect::<Vec<_>>();
        for (_, cells) in &self.word_tokens {
            occ.extend(cells.iter().copied());
        }
        for (_, cells) in &self.decoys {
            occ.extend(cells.iter().copied());
        }
        occ
    }

    fn random_span(&self, occupied: &[(i32, i32)], width: i32) -> Vec<(i32, i32)> {
        loop {
            let x = rand::gen_range(0, GRID_W - width + 1);
            let y = rand::gen_range(0, GRID_H);
            let cells: Vec<(i32, i32)> = (0..width).map(|i| (x + i, y)).collect();
            if cells.iter().all(|c| !occupied.contains(c)) {
                return cells;
            }
        }
    }

    fn decoy_candidates(&self) -> Vec<String> {
        let mut out = Vec::new();
        for s in &self.sentences {
            for w in s {
                if !out.contains(w) {
                    out.push(w.clone());
                }
            }
        }
        for w in fallback_pool(self.lang) {
            if !out.contains(&w) {
                out.push(w);
            }
        }
        out
    }

    fn spawn_board(&mut self) {
        self.word_tokens.clear();
        self.decoys.clear();
        if self.completed || self.word_index >= self.words.len() {
            return;
        }
        let mut occupied: Vec<(i32, i32)> =
            self.snake.iter().map(|c| (c.0 as i32, c.1 as i32)).collect();
        // place all sentence words
        for (i, w) in self.words.iter().enumerate() {
            let width = token_width(w);
            let cells = self.random_span(&occupied, width);
            occupied.extend(cells.iter().copied());
            self.word_tokens.push((i, cells));
        }
        // decoys
        let candidates = self.decoy_candidates();
        let mut chosen: Vec<String> = Vec::new();
        let mut pool = candidates.clone();
        while chosen.len() < 3 {
            if pool.is_empty() {
                let fb = fallback_pool(self.lang);
                if !fb.is_empty() {
                    chosen.push(fb[0].clone());
                } else {
                    chosen.push("x".to_owned());
                }
                continue;
            }
            let idx = rand::gen_range(0, pool.len());
            chosen.push(pool.remove(idx));
        }
        for w in chosen {
            let width = token_width(&w);
            let cells = self.random_span(&occupied, width);
            occupied.extend(cells.iter().copied());
            self.decoys.push((w, cells));
        }
    }

    fn collide_reset(&mut self) {
        self.reset_snake();
        self.word_index = 0;
        self.completed = false;
        self.spawn_board();
        self.feedback = Some("Crash - try again".to_owned());
        self.feedback_until = 0.0;
        self.crash_hint = true;
    }

    fn find_word_token(&self, pos: (i32, i32)) -> Option<usize> {
        self.word_tokens.iter().position(|(_, cells)| cells.contains(&pos))
    }
    fn find_decoy(&self, pos: (i32, i32)) -> Option<usize> {
        self.decoys.iter().position(|(_, cells)| cells.contains(&pos))
    }

    fn step(&mut self) -> bool {
        if self.completed {
            return false;
        }
        let head = self.snake[0];
        let hx = head.0 as i32;
        let hy = head.1 as i32;
        let nx = hx + self.dir.0 as i32;
        let ny = hy + self.dir.1 as i32;
        if nx < 0 || ny < 0 || nx >= GRID_W || ny >= GRID_H {
            self.collide_reset();
            return false;
        }
        let newf = (nx as f32, ny as f32);
        if self
            .snake
            .iter()
            .any(|&c| c.0 as i32 == nx && c.1 as i32 == ny)
        {
            self.collide_reset();
            return false;
        }
        // sentence word token?
        if let Some(ti) = self.find_word_token((nx, ny)) {
            let (idx, _) = &self.word_tokens[ti];
            let idx = *idx;
            let word = self.words[idx].clone();
            if idx == self.word_index {
                // correct eat
                self.score += 1;
                self.snake.insert(0, newf); // grow
                self.word_tokens.remove(ti);
                self.word_index += 1;
                if self.word_index >= self.words.len() {
                    self.completed = true;
                    self.word_tokens.clear();
                    self.decoys.clear();
                    self.feedback = Some("Sentence complete".to_owned());
                    self.feedback_until = f64::INFINITY;
                    self.crash_hint = false;
                    self.screen = Screen::Complete;
                } else {
                    self.feedback = Some("Correct!".to_owned());
                    self.feedback_until = 0.0;
                    self.crash_hint = false;
                }
                return true;
            } else {
                // wrong order
                self.score = (self.score - 1).max(0);
                let token = self.word_tokens.remove(ti);
                self.snake.pop();
                self.snake.insert(0, newf);
                // respawn same word with same width
                let width = token.1.len() as i32;
                let occupied = self.occupied_cells();
                let cells = self.random_span(&occupied, width);
                self.word_tokens.push((idx, cells));
                self.feedback = Some(format!("Wrong: {}", word));
                self.feedback_until = 0.0;
                self.crash_hint = false;
                return true;
            }
        }
        // decoy?
        if let Some(i) = self.find_decoy((nx, ny)) {
            let word = self.decoys[i].0.clone();
            let width = self.decoys[i].1.len() as i32;
            self.score = (self.score - 1).max(0);
            self.decoys.remove(i);
            self.snake.pop();
            self.snake.insert(0, newf);
            let occupied = self.occupied_cells();
            let cells = self.random_span(&occupied, width);
            self.decoys.push((word.clone(), cells));
            self.feedback = Some(format!("Wrong: {}", word));
            self.feedback_until = 0.0;
            self.crash_hint = false;
            return true;
        }
        // normal move
        self.snake.pop();
        self.snake.insert(0, newf);
        true
    }

    fn try_set_dir(&mut self, new: (f32, f32)) {
        if self.dir.0 + new.0 == 0.0 && self.dir.1 + new.1 == 0.0 {
            return;
        }
        self.dir = new;
    }

    fn switch_language(&mut self, lang: Lang) {
        if self.lang == lang {
            return;
        }
        self.lang = lang;
        self.settings.lang = lang_index(lang);
        save_settings(&self.settings);
        self.sentences = sentences(lang);
        self.sentence_index = 0;
        self.words = self.sentences[0].clone();
        self.word_index = 0;
        self.completed = false;
        self.reset_snake();
        self.spawn_board();
        self.feedback = None;
        self.feedback_until = 0.0;
        self.crash_hint = false;
    }

    fn continue_sentence(&mut self) {
        if !self.completed {
            return;
        }
        if self.sentence_index + 1 < self.sentences.len() {
            self.sentence_index += 1;
        } else {
            self.sentence_index = 0;
        }
        self.words = self.sentences[self.sentence_index].clone();
        self.word_index = 0;
        self.completed = false;
        self.reset_snake();
        self.spawn_board();
        self.feedback = None;
        self.feedback_until = 0.0;
        self.crash_hint = false;
        self.screen = Screen::Playing;
    }

    fn in_rect(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        self.mouse.0 >= x && self.mouse.0 <= x + w && self.mouse.1 >= y && self.mouse.1 <= y + h
    }

    fn update(&mut self) {
        self.mouse = mouse_position();
        match self.screen {
            Screen::Title => self.update_title(),
            Screen::HowToPlay => self.update_howto(),
            Screen::Settings => self.update_settings(),
            Screen::Playing => self.update_playing(),
            Screen::Complete => self.update_complete(),
        }
    }

    fn update_title(&mut self) {
        let clicked = is_mouse_button_pressed(MouseButton::Left);
        if self.tutorial_overlay {
            if clicked || is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter) {
                self.tutorial_overlay = false;
                self.seen_tutorial = true;
                save_seen();
            }
            return;
        }
        let bx = (screen_width() - 200.0) / 2.0;
        if clicked {
            if self.in_rect(bx, 170.0, 200.0, 40.0) { self.start_play(); }
            if self.in_rect(bx, 220.0, 200.0, 40.0) { self.screen = Screen::HowToPlay; }
            if self.in_rect(bx, 270.0, 200.0, 40.0) { self.screen = Screen::Settings; }
            let start_x = (screen_width() - (3.0 * 70.0 + 2.0 * 10.0)) / 2.0;
            for i in 0..3 {
                let x = start_x + i as f32 * 80.0;
                if self.in_rect(x, 360.0, 70.0, 34.0) {
                    self.settings.lang = i;
                    save_settings(&self.settings);
                    self.lang = lang_from_index(i);
                }
            }
        }
        if is_key_pressed(KeyCode::Key1) { self.settings.lang = 0; save_settings(&self.settings); self.lang = Lang::English; }
        if is_key_pressed(KeyCode::Key2) { self.settings.lang = 1; save_settings(&self.settings); self.lang = Lang::German; }
        if is_key_pressed(KeyCode::Key3) { self.settings.lang = 2; save_settings(&self.settings); self.lang = Lang::Japanese; }
    }

    fn update_howto(&mut self) {
        let clicked = is_mouse_button_pressed(MouseButton::Left);
        let bx = (screen_width() - 200.0) / 2.0;
        if clicked && self.in_rect(bx, 420.0, 200.0, 44.0) { self.screen = Screen::Title; }
        if is_key_pressed(KeyCode::Escape) { self.screen = Screen::Title; }
    }

    fn update_settings(&mut self) {
        let clicked = is_mouse_button_pressed(MouseButton::Left);
        let bx = (screen_width() - 200.0) / 2.0;
        if clicked {
            let start_x = (screen_width() - (3.0 * 90.0 + 2.0 * 10.0)) / 2.0;
            for i in 0..3 {
                let x = start_x + i as f32 * 100.0;
                if self.in_rect(x, 150.0, 90.0, 40.0) {
                    self.settings.speed = i;
                    save_settings(&self.settings);
                }
            }
            if self.in_rect(bx, 260.0, 200.0, 40.0) {
                self.settings.sound = !self.settings.sound;
                save_settings(&self.settings);
            }
            if self.in_rect(bx, 360.0, 200.0, 44.0) { self.screen = Screen::Title; }
        }
        if is_key_pressed(KeyCode::Escape) { self.screen = Screen::Title; }
    }

    fn update_playing(&mut self) {
        if self.tutorial_overlay {
            if is_mouse_button_pressed(MouseButton::Left)
                || is_key_pressed(KeyCode::Space)
                || is_key_pressed(KeyCode::Enter)
                || is_key_pressed(KeyCode::Escape)
            {
                self.tutorial_overlay = false;
                self.seen_tutorial = true;
                save_seen();
            }
            return;
        }
        if is_key_pressed(KeyCode::Key1) { self.switch_language(Lang::English); }
        if is_key_pressed(KeyCode::Key2) { self.switch_language(Lang::German); }
        if is_key_pressed(KeyCode::Key3) { self.switch_language(Lang::Japanese); }
        if is_key_pressed(KeyCode::Left) { self.try_set_dir((-1.0, 0.0)); }
        if is_key_pressed(KeyCode::Right) { self.try_set_dir((1.0, 0.0)); }
        if is_key_pressed(KeyCode::Up) { self.try_set_dir((0.0, -1.0)); }
        if is_key_pressed(KeyCode::Down) { self.try_set_dir((0.0, 1.0)); }
        let arrow_pressed = is_key_pressed(KeyCode::Left)
            || is_key_pressed(KeyCode::Right)
            || is_key_pressed(KeyCode::Up)
            || is_key_pressed(KeyCode::Down);
        if !self.started {
            if arrow_pressed {
                self.started = true;
                self.last_step = get_time();
            } else {
                if self.crash_hint && self.feedback.is_some() {
                    if self.feedback_until == 0.0 { self.feedback_until = get_time() + 1.0; }
                    else if get_time() >= self.feedback_until {
                        self.feedback = None; self.feedback_until = 0.0; self.crash_hint = false;
                    }
                }
                return;
            }
        }
        if self.crash_hint && self.feedback.is_some() {
            if self.feedback_until == 0.0 { self.feedback_until = get_time() + 1.0; }
            else if get_time() >= self.feedback_until {
                self.feedback = None; self.feedback_until = 0.0; self.crash_hint = false;
            }
        }
        let now = get_time();
        if now - self.last_step >= self.step_interval() {
            self.last_step = now;
            self.step();
        }
    }

    fn update_complete(&mut self) {
        if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter) {
            self.continue_sentence();
            return;
        }
        let clicked = is_mouse_button_pressed(MouseButton::Left);
        let bw = GRID_W as f32 * CELL;
        let bx = BOARD_X + (bw - 200.0) / 2.0;
        let by = BOARD_Y + 80.0 + 200.0 + 20.0;
        if clicked && self.in_rect(bx, by, 200.0, 40.0) {
            self.continue_sentence();
        }
    }

    fn hud(&self) -> Vec<String> {
        let mut lines = Vec::new();
        lines.push(format!("Score: {}", self.score));
        lines.push(format!("Language: {}", lang_name(self.lang)));
        let mut parts: Vec<String> = Vec::new();
        for (i, w) in self.words.iter().enumerate() {
            if i < self.word_index {
                parts.push(format!("[{}]", w));
            } else if i == self.word_index {
                parts.push(format!(">{}<", w));
            } else {
                parts.push(w.clone());
            }
        }
        lines.push(format!("Sentence: {}", parts.join(" ")));
        if let Some(fb) = &self.feedback {
            lines.push(fb.clone());
        }
        lines
    }

    fn draw(&self) {
        clear_background(BG);
        match self.screen {
            Screen::Title => self.draw_title(),
            Screen::HowToPlay => self.draw_howto(),
            Screen::Settings => self.draw_settings(),
            Screen::Playing => self.draw_playing(),
            Screen::Complete => self.draw_complete(),
        }
    }

    fn draw_button(&self, x: f32, y: f32, w: f32, h: f32, label: &str, base: Color) {
        let hover = self.in_rect(x, y, w, h);
        let c = if hover { LCD_DARK } else { base };
        draw_rectangle(x, y, w, h, c);
        draw_rectangle_lines(x, y, w, h, 2.0, LCD_DARKEST);
        let tw = dot_text_width(label, 2.0);
        draw_dot_text(label, x + (w - tw) / 2.0, y + (h - 14.0) / 2.0, 2.0, LCD_DARKEST);
    }

    fn draw_title(&self) {
        let title = "WORD SNAKE";
        let tw = dot_text_width(title, 4.0);
        draw_dot_text(title, (screen_width() - tw) / 2.0, 60.0, 4.0, LCD_DARKEST);
        draw_dot_text("COLLECT WORDS IN ORDER", (screen_width() - dot_text_width("COLLECT WORDS IN ORDER", 2.0)) / 2.0, 110.0, 2.0, LCD_DARK);
        let bx = (screen_width() - 200.0) / 2.0;
        self.draw_button(bx, 170.0, 200.0, 40.0, "PLAY", LCD_MID);
        self.draw_button(bx, 220.0, 200.0, 40.0, "HOW TO PLAY", LCD_MID);
        self.draw_button(bx, 270.0, 200.0, 40.0, "SETTINGS", LCD_MID);
        draw_dot_text("LANGUAGE", (screen_width() - dot_text_width("LANGUAGE", 2.0)) / 2.0, 340.0, 2.0, LCD_DARKEST);
        let labels = ["EN", "DE", "JA"];
        let start_x = (screen_width() - (3.0 * 70.0 + 2.0 * 10.0)) / 2.0;
        for (i, label) in labels.iter().enumerate() {
            let x = start_x + i as f32 * 80.0;
            let base = if self.settings.lang == i { LCD_DARK } else { LCD_MID };
            self.draw_button(x, 360.0, 70.0, 34.0, label, base);
        }
        if self.tutorial_overlay {
            draw_rectangle(30.0, 90.0, screen_width() - 60.0, 300.0, LCD_LIGHT);
            draw_rectangle_lines(30.0, 90.0, screen_width() - 60.0, 300.0, 2.0, LCD_DARKEST);
            draw_dot_text("WELCOME", 60.0, 120.0, 3.0, LCD_DARKEST);
            let lines = [
                "ALL WORDS ON BOARD",
                "EAT IN ORDER",
                "DECOYS COST 1 POINT",
                "ARROWS MOVE 1-2-3 LANG",
                "CRASH RESETS SENTENCE",
            ];
            for (i, l) in lines.iter().enumerate() {
                draw_dot_text(l, 60.0, 170.0 + i as f32 * 28.0, 2.0, LCD_DARKEST);
            }
            draw_dot_text("PRESS ANY KEY", 60.0, 340.0, 2.0, LCD_DARK);
        }
    }

    fn draw_howto(&self) {
        draw_dot_text("HOW TO PLAY", 60.0, 40.0, 3.0, LCD_DARKEST);
        let lines = [
            "READ SENTENCE IN HUD",
            "ALL WORDS ON THE BOARD",
            "EAT TARGET WORD IN ORDER",
            "DECOYS COST 1 POINT",
            "SPACE TO CONTINUE",
            "1 2 3 SWITCH LANGUAGE",
            "CRASH RESETS SENTENCE",
        ];
        for (i, l) in lines.iter().enumerate() {
            draw_dot_text(l, 40.0, 110.0 + i as f32 * 34.0, 2.0, LCD_DARKEST);
        }
        let bx = (screen_width() - 200.0) / 2.0;
        self.draw_button(bx, 420.0, 200.0, 44.0, "BACK", LCD_MID);
    }

    fn draw_settings(&self) {
        draw_dot_text("SETTINGS", 60.0, 40.0, 3.0, LCD_DARKEST);
        draw_dot_text("SPEED", 60.0, 120.0, 2.0, LCD_DARKEST);
        let speed_labels = ["SLOW", "NORM", "FAST"];
        let start_x = (screen_width() - (3.0 * 90.0 + 2.0 * 10.0)) / 2.0;
        for (i, label) in speed_labels.iter().enumerate() {
            let x = start_x + i as f32 * 100.0;
            let base = if self.settings.speed == i { LCD_DARK } else { LCD_MID };
            self.draw_button(x, 150.0, 90.0, 40.0, label, base);
        }
        draw_dot_text("SOUND", 60.0, 230.0, 2.0, LCD_DARKEST);
        let snd = if self.settings.sound { "ON" } else { "OFF" };
        let bx = (screen_width() - 200.0) / 2.0;
        self.draw_button(bx, 260.0, 200.0, 40.0, snd, if self.settings.sound { LCD_DARK } else { LCD_MID });
        self.draw_button(bx, 360.0, 200.0, 44.0, "BACK", LCD_MID);
    }

    fn draw_playing(&self) {
        // top score in dotted 5x7 font, top-right, no frame
        let score_text = format!("{}", self.score);
        let stw = dot_text_width(&score_text, 2.0);
        let right_edge = BOARD_X + GRID_W as f32 * CELL;
        draw_dot_text(&score_text, right_edge - stw, 10.0, 2.0, LCD_DARKEST);

        // board grid
        draw_nokia_grid();

        // snake: head + body with tapered tail (last 3 segments 8px -> 6px -> 4px)
        let len = self.snake.len();
        for (i, c) in self.snake.iter().enumerate() {
            let cell = (c.0, c.1);
            if i == 0 {
                draw_snake_head(cell, self.dir, LCD_DARKEST);
            } else {
                // taper last 3 segments
                let from_tail = len - 1 - i; // 0 = tail tip
                let width = if len <= 1 {
                    8.0
                } else if from_tail == 0 {
                    4.0
                } else if from_tail == 1 {
                    6.0
                } else if from_tail == 2 {
                    8.0
                } else {
                    8.0
                };
                if width >= 8.0 {
                    draw_snake_block(cell, LCD_DARKEST, true, true, true, true);
                } else {
                    draw_snake_segment(cell, LCD_DARKEST, width);
                }
            }
        }

        // sentence word tokens (target = darkest, future = mid, eaten words not on board)
        let blink_frame = ((get_time() * 4.0) as usize) % 2;
        for (idx, cells) in &self.word_tokens {
            let is_target = *idx == self.word_index;
            let bg = if is_target { LCD_DARKEST } else { LCD_MID };
            let fg = if is_target { LCD_LIGHT } else { LCD_DARKEST };
            let min_x = cells.iter().map(|c| c.0).min().unwrap();
            let max_x = cells.iter().map(|c| c.0).max().unwrap();
            let y = cells[0].1;
            let px = BOARD_X + min_x as f32 * CELL + 1.0;
            let py = BOARD_Y + y as f32 * CELL + 1.0;
            let w = (max_x - min_x + 1) as f32 * CELL - 2.0;
            let h = CELL - 2.0;
            draw_rectangle(px, py, w, h, bg);
            draw_rectangle_lines(px, py, w, h, 1.0, LCD_DARK);
            let label = &self.words[*idx];
            let scale = if dot_text_width(label, 2.0) <= w - 4.0 { 2.0 } else { 1.0 };
            let tw = dot_text_width(label, scale);
            let th = 7.0 * scale;
            draw_dot_text(label, px + (w - tw) / 2.0, py + (h - th) / 2.0, scale, fg);
            if is_target {
                // blink marker on target to read as "food"
                let anchor = cells[0];
                // draw small cross at top-right corner of the tile as a food cue
                let cx = BOARD_X + anchor.0 as f32 * CELL;
                let cy = BOARD_Y + anchor.1 as f32 * CELL;
                let p = PX;
                if blink_frame % 2 == 0 {
                    draw_rectangle(cx + 1.0 * p, cy + 1.0 * p, p, p, LCD_LIGHT);
                } else {
                    draw_rectangle(cx + 1.0 * p, cy + 1.0 * p, p, p, LCD_MID);
                }
            }
        }

        // decoys: label plate + blinking 4x4 cross/plus food marker
        for (w, cells) in &self.decoys {
            let min_x = cells.iter().map(|c| c.0).min().unwrap();
            let max_x = cells.iter().map(|c| c.0).max().unwrap();
            let y = cells[0].1;
            let px = BOARD_X + min_x as f32 * CELL + 1.0;
            let py = BOARD_Y + y as f32 * CELL + 1.0;
            let ww = (max_x - min_x + 1) as f32 * CELL - 2.0;
            let h = CELL - 2.0;
            draw_rectangle(px, py, ww, h, Color { r: LCD_LIGHT.r, g: LCD_LIGHT.g, b: LCD_LIGHT.b, a: 0.90 });
            draw_rectangle_lines(px, py, ww, h, 1.0, LCD_DARK);
            let scale = if dot_text_width(w, 2.0) <= ww - 6.0 { 2.0 } else { 1.0 };
            let tw = dot_text_width(w, scale);
            let th = 7.0 * scale;
            draw_dot_text(w, px + (ww - tw) / 2.0, py + (h - th) / 2.0, scale, LCD_DARK);
            // blinking cross/plus marker on anchor cell (drawn on top)
            let anchor = cells[0];
            draw_food_cross(anchor, blink_frame, LCD_DARKEST);
        }

        if !self.started && !self.completed {
            let msg = "PRESS ARROW KEY";
            let tw = dot_text_width(msg, 2.0);
            draw_dot_text(msg, BOARD_X + (GRID_W as f32 * CELL - tw) / 2.0, BOARD_Y + GRID_H as f32 * CELL + 8.0, 2.0, LCD_DARKEST);
        }

        // small bottom HUD line: sentence progress
        let mut parts: String = String::new();
        for (i, w) in self.words.iter().enumerate() {
            if i > 0 { parts.push(' '); }
            if i < self.word_index { parts.push('['); parts.push_str(&w.to_uppercase()); parts.push(']'); }
            else if i == self.word_index { parts.push('>'); parts.push_str(&w.to_uppercase()); parts.push('<'); }
            else { parts.push_str(&w.to_uppercase()); }
        }
        // draw on one line, scale 1 to fit
        let scale = 1.0;
        let tw = dot_text_width(&parts, scale);
        let max_w = GRID_W as f32 * CELL;
        let use_scale = if tw <= max_w { 1.0 } else { 1.0 }; // keep 1, let it clip if long
        draw_dot_text(&parts, BOARD_X, BOARD_Y + GRID_H as f32 * CELL + 10.0, use_scale, LCD_DARKEST);

        // feedback line
        if let Some(fb) = &self.feedback {
            let fb_up = fb.to_uppercase();
            draw_dot_text(&fb_up, BOARD_X, BOARD_Y + GRID_H as f32 * CELL + 22.0, 1.0, LCD_DARK);
        }

        if self.tutorial_overlay {
            draw_rectangle(BOARD_X, BOARD_Y + 40.0, GRID_W as f32 * CELL, 200.0, LCD_LIGHT);
            draw_rectangle_lines(BOARD_X, BOARD_Y + 40.0, GRID_W as f32 * CELL, 200.0, 2.0, LCD_DARKEST);
            draw_dot_text("HOW TO PLAY", BOARD_X + 10.0, BOARD_Y + 55.0, 2.0, LCD_DARKEST);
            let lines = [
                "ALL WORDS ON BOARD",
                "EAT TARGET IN ORDER",
                "DECOYS COST 1 POINT",
                "ARROWS MOVE 1-2-3 LANG",
                "CRASH RESETS SENTENCE",
            ];
            for (i, l) in lines.iter().enumerate() {
                draw_dot_text(l, BOARD_X + 10.0, BOARD_Y + 85.0 + i as f32 * 20.0, 1.0, LCD_DARKEST);
            }
            draw_dot_text("PRESS ANY KEY", BOARD_X + 10.0, BOARD_Y + 210.0, 1.0, LCD_DARK);
        }
    }

    fn draw_complete(&self) {
        self.draw_playing_board_only();
        // overlay
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color { r: 155.0/255.0, g: 188.0/255.0, b: 15.0/255.0, a: 0.85 });
        let bx = BOARD_X;
        let by = BOARD_Y + 80.0;
        let bw = GRID_W as f32 * CELL;
        let bh = 200.0;
        draw_rectangle(bx, by, bw, bh, LCD_LIGHT);
        draw_rectangle_lines(bx, by, bw, bh, 2.0, LCD_DARKEST);
        draw_dot_text("SENTENCE COMPLETE", bx + 10.0, by + 16.0, 2.0, LCD_DARKEST);
        let sentence = self.words.join(" ").to_uppercase();
        draw_dot_text(&sentence, bx + 10.0, by + 50.0, 2.0, LCD_DARK);
        let score_line = format!("SCORE {}", self.score);
        draw_dot_text(&score_line, bx + 10.0, by + 80.0, 2.0, LCD_DARKEST);
        if self.sentence_index + 1 < self.sentences.len() {
            let next = format!("NEXT {}", self.sentences[self.sentence_index + 1].join(" ").to_uppercase());
            // clip-ish: draw at scale 1
            draw_dot_text(&next, bx + 10.0, by + 110.0, 1.0, LCD_DARK);
        }
        draw_dot_text("SPACE TO CONTINUE", bx + 10.0, by + 150.0, 1.0, LCD_DARK);
        let btn_x = bx + (bw - 200.0) / 2.0;
        self.draw_button(btn_x, by + bh + 20.0, 200.0, 40.0, "CONTINUE", LCD_MID);
    }

    fn draw_playing_board_only(&self) {
        // score
        let score_text = format!("{}", self.score);
        let stw = dot_text_width(&score_text, 2.0);
        let right_edge = BOARD_X + GRID_W as f32 * CELL;
        draw_dot_text(&score_text, right_edge - stw, 10.0, 2.0, LCD_DARKEST);
        draw_nokia_grid();
        let len = self.snake.len();
        for (i, c) in self.snake.iter().enumerate() {
            let cell = (c.0, c.1);
            if i == 0 {
                draw_snake_head(cell, self.dir, LCD_DARKEST);
            } else {
                let from_tail = len - 1 - i;
                let width = if from_tail == 0 { 4.0 } else if from_tail == 1 { 6.0 } else { 8.0 };
                if width >= 8.0 {
                    draw_snake_block(cell, LCD_DARKEST, true, true, true, true);
                } else {
                    draw_snake_segment(cell, LCD_DARKEST, width);
                }
            }
        }
        for (idx, cells) in &self.word_tokens {
            let is_target = *idx == self.word_index;
            let bg = if is_target { LCD_DARKEST } else { LCD_MID };
            let fg = if is_target { LCD_LIGHT } else { LCD_DARKEST };
            let min_x = cells.iter().map(|c| c.0).min().unwrap();
            let max_x = cells.iter().map(|c| c.0).max().unwrap();
            let y = cells[0].1;
            let px = BOARD_X + min_x as f32 * CELL + 1.0;
            let py = BOARD_Y + y as f32 * CELL + 1.0;
            let w = (max_x - min_x + 1) as f32 * CELL - 2.0;
            let h = CELL - 2.0;
            draw_rectangle(px, py, w, h, bg);
            draw_rectangle_lines(px, py, w, h, 1.0, LCD_DARK);
            let label = &self.words[*idx];
            let scale = if dot_text_width(label, 2.0) <= w - 4.0 { 2.0 } else { 1.0 };
            let tw = dot_text_width(label, scale);
            let th = 7.0 * scale;
            draw_dot_text(label, px + (w - tw) / 2.0, py + (h - th) / 2.0, scale, fg);
        }
        let blink_frame = ((get_time() * 4.0) as usize) % 2;
        for (w, cells) in &self.decoys {
            let anchor = cells[0];
            draw_food_cross(anchor, blink_frame, LCD_DARK);
            let min_x = cells.iter().map(|c| c.0).min().unwrap();
            let max_x = cells.iter().map(|c| c.0).max().unwrap();
            let y = cells[0].1;
            let px = BOARD_X + min_x as f32 * CELL + 1.0;
            let py = BOARD_Y + y as f32 * CELL + 1.0;
            let ww = (max_x - min_x + 1) as f32 * CELL - 2.0;
            let h = CELL - 2.0;
            draw_rectangle(px, py, ww, h, Color { r: LCD_LIGHT.r, g: LCD_LIGHT.g, b: LCD_LIGHT.b, a: 0.85 });
            draw_rectangle_lines(px, py, ww, h, 1.0, LCD_DARK);
            let scale = if dot_text_width(w, 2.0) <= ww - 4.0 { 2.0 } else { 1.0 };
            let tw = dot_text_width(w, scale);
            let th = 7.0 * scale;
            draw_dot_text(w, px + (ww - tw) / 2.0, py + (h - th) / 2.0, scale, LCD_DARK);
        }
    }
}

// ---------- entry ----------

fn window_conf() -> Conf {
    Conf {
        window_title: "Word Snake".to_owned(),
        window_width: 520,
        window_height: 560,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let screenshot_path: Option<String> = args
        .iter()
        .position(|a| a == "--screenshot")
        .and_then(|i| args.get(i + 1))
        .cloned();
    let self_test_path: Option<String> = args
        .iter()
        .position(|a| a == "--self-test")
        .and_then(|i| args.get(i + 1))
        .cloned();

    if let Some(p) = self_test_path {
        let steps = run_self_test();
        let out = serde_json::json!({"version": 1, "steps": steps});
        std::fs::write(&p, serde_json::to_string_pretty(&out).unwrap()).unwrap();
        return;
    }

    let mut game = Game::new();
    let mut frame: u32 = 0;
    loop {
        game.update();
        game.draw();
        if let Some(p) = &screenshot_path {
            frame += 1;
            if frame > 120 {
                let img = macroquad::texture::get_screen_data();
                img.export_png(p);
                break;
            }
        }
        next_frame().await;
    }
}

fn run_self_test() -> serde_json::Value {
    let mut steps: Vec<serde_json::Value> = Vec::new();

    let mut g = Game::new();
    g.screen = Screen::Playing;
    let before = g.snake[0];
    let moved = g.step();
    let after = g.snake[0];
    let step_move_passed = moved && (after.0 != before.0 || after.1 != before.1);
    steps.push(serde_json::json!({"step":"move","passed":step_move_passed,"detail":format!("{} -> {}", before.0, after.0)}));

    let mut g0 = Game::new();
    g0.screen = Screen::Playing;
    let mut occ: Vec<(i32,i32)> = g0.snake.iter().map(|c|(c.0 as i32,c.1 as i32)).collect();
    for (_, cells) in &g0.word_tokens { for c in cells { if occ.contains(c) {} occ.push(*c); } }
    for (_, cells) in &g0.decoys { for c in cells { if occ.contains(c) {} occ.push(*c); } }
    // overlap check
    let mut all = Vec::new();
    let mut overlap = false;
    for c in &occ { if all.contains(c) { overlap = true; } all.push(*c); }
    let board_passed = g0.word_tokens.len() == g0.words.len() && g0.decoys.len() == 3 && !overlap;
    steps.push(serde_json::json!({"step":"board","passed":board_passed,"detail":format!("word_tokens={}, decoys={}, overlap={}", g0.word_tokens.len(), g0.decoys.len(), overlap)}));

    let mut gs = Game::new();
    gs.screen = Screen::Playing;
    gs.started = true;
    gs.dir = (1.0, 0.0);
    gs.try_set_dir((0.0, -1.0));
    let up_ok = gs.dir == (0.0, -1.0);
    gs.dir = (1.0, 0.0);
    gs.try_set_dir((-1.0, 0.0));
    let reverse_ignored = gs.dir == (1.0, 0.0);
    steps.push(serde_json::json!({"step":"steering","passed":up_ok && reverse_ignored,"detail":format!("up_ok={}, reverse_ignored={}", up_ok, reverse_ignored)}));

    // correct eat
    let mut g2 = Game::new();
    g2.screen = Screen::Playing;
    g2.started = true;
    let tpos = g2.word_tokens.iter().find(|(i,_)| *i==0).unwrap().1[0];
    let (tx, ty) = tpos;
    let (sx, sy, dir) = if tx > 0 { (tx-1, ty, (1.0,0.0)) } else { (tx+1, ty, (-1.0,0.0)) };
    g2.snake = vec![(sx as f32, sy as f32)];
    g2.dir = dir;
    let score_before = g2.score;
    let wi_before = g2.word_index;
    let len_before = g2.snake.len();
    let tokens_before = g2.word_tokens.len();
    g2.step();
    let ate = g2.score == score_before + 1;
    let word_advanced = g2.word_index == wi_before + 1;
    let grew = g2.snake.len() == len_before + 1;
    let token_removed = g2.word_tokens.len() == tokens_before - 1;
    steps.push(serde_json::json!({"step":"act","passed":ate && word_advanced && grew && token_removed,"detail":format!("score {}->{}, wi {}->{}, len {}->{}, tokens {}->{}", score_before, g2.score, wi_before, g2.word_index, len_before, g2.snake.len(), tokens_before, g2.word_tokens.len())}));

    // decoy eat
    let mut gd = Game::new();
    gd.screen = Screen::Playing;
    gd.started = true;
    let decoy = gd.decoys[0].clone();
    let (dx, dy) = decoy.1[0];
    let (sx, sy, dir) = if dx > 0 { (dx-1, dy, (1.0,0.0)) } else { (dx+1, dy, (-1.0,0.0)) };
    gd.snake = vec![(sx as f32, sy as f32)];
    gd.dir = dir;
    let score_before_d = gd.score;
    let wi_before_d = gd.word_index;
    let len_before_d = gd.snake.len();
    let tokens_before_d = gd.word_tokens.len();
    gd.step();
    let no_progress = gd.word_index == wi_before_d;
    let no_grow = gd.snake.len() == len_before_d;
    let board_ok_d = gd.decoys.len() == 3;
    let tokens_same = gd.word_tokens.len() == tokens_before_d;
    let feedback_ok_d = gd.feedback.as_deref() == Some(&format!("Wrong: {}", decoy.0));
    steps.push(serde_json::json!({"step":"decoy","passed":no_progress && no_grow && board_ok_d && tokens_same && feedback_ok_d,"detail":format!("score {}->{}, progress {}->{}, decoys {}, tokens {}", score_before_d, gd.score, wi_before_d, gd.word_index, gd.decoys.len(), gd.word_tokens.len())}));

    // collision reset
    let mut gc = Game::new();
    gc.screen = Screen::Playing;
    gc.started = true;
    gc.snake = vec![((GRID_W-1) as f32, 5.0), ((GRID_W-2) as f32, 5.0), ((GRID_W-3) as f32, 5.0)];
    gc.dir = (1.0, 0.0);
    let score_before_c = gc.score;
    let lang_before_c = gc.lang;
    gc.step();
    let reset_snake = gc.snake == vec![(5.0, 5.0), (4.0, 5.0), (3.0, 5.0)];
    let reset_progress = gc.word_index == 0;
    let score_kept = gc.score == score_before_c;
    let lang_kept = gc.lang == lang_before_c;
    let board_ok_c = gc.word_tokens.len() == gc.words.len() && gc.decoys.len() == 3;
    steps.push(serde_json::json!({"step":"collision","passed":reset_snake && reset_progress && score_kept && lang_kept && board_ok_c,"detail":format!("snake_reset={}, progress_reset={}, score_kept={}, lang_kept={}, board_ok={}", reset_snake, reset_progress, score_kept, lang_kept, board_ok_c)}));

    // sentence completion
    let mut gcomp = Game::new();
    gcomp.screen = Screen::Playing;
    gcomp.started = true;
    let last_idx = gcomp.words.len() - 1;
    gcomp.word_index = last_idx;
    gcomp.word_tokens.retain(|(i, _)| *i == last_idx);
    if gcomp.word_tokens.is_empty() {
        gcomp.word_tokens.push((last_idx, vec![(2,2)]));
    }
    let tpos_c = gcomp.word_tokens[0].1[0];
    let (txc, tyc) = tpos_c;
    let (sxc, syc, dirc) = if txc > 0 { (txc-1, tyc, (1.0,0.0)) } else { (txc+1, tyc, (-1.0,0.0)) };
    gcomp.snake = vec![(sxc as f32, syc as f32)];
    gcomp.dir = dirc;
    gcomp.step();
    let completed = gcomp.completed;
    let screen_complete = gcomp.screen == Screen::Complete;
    let feedback_ok = gcomp.feedback.as_deref() == Some("Sentence complete");
    steps.push(serde_json::json!({"step":"completion","passed":completed && screen_complete && feedback_ok,"detail":format!("completed={}, screen_complete={}, feedback={:?}", completed, screen_complete, gcomp.feedback)}));

    // continue
    let score_before_cont = gcomp.score;
    gcomp.continue_sentence();
    let continued = !gcomp.completed && gcomp.word_index == 0 && gcomp.screen == Screen::Playing;
    let snake_reset_cont = gcomp.snake == vec![(5.0, 5.0), (4.0, 5.0), (3.0, 5.0)];
    let score_kept_cont = gcomp.score == score_before_cont;
    let tokens_spawned = gcomp.word_tokens.len() == gcomp.words.len();
    steps.push(serde_json::json!({"step":"continue","passed":continued && snake_reset_cont && score_kept_cont && tokens_spawned,"detail":format!("completed={}, word_index={}, screen={:?}, score_kept={}, tokens={}", gcomp.completed, gcomp.word_index, gcomp.screen, score_kept_cont, gcomp.word_tokens.len())}));

    // language switch
    let mut gl = Game::new();
    gl.screen = Screen::Playing;
    gl.score = 5;
    gl.switch_language(Lang::German);
    let lang_ok = gl.lang == Lang::German;
    let first_sentence = gl.words == sentences(Lang::German)[0];
    let progress_reset = gl.word_index == 0;
    let score_kept_l = gl.score == 5;
    let snake_reset_l = gl.snake == vec![(5.0, 5.0), (4.0, 5.0), (3.0, 5.0)];
    let board_ok_l = gl.word_tokens.len() == gl.words.len() && gl.decoys.len() == 3;
    steps.push(serde_json::json!({"step":"language","passed":lang_ok && first_sentence && progress_reset && score_kept_l && snake_reset_l && board_ok_l,"detail":format!("lang_ok={}, first_sentence={}, progress_reset={}, score_kept={}, snake_reset={}, board_ok={}", lang_ok, first_sentence, progress_reset, score_kept_l, snake_reset_l, board_ok_l)}));

    // hud
    let g3 = Game::new();
    let lines = g3.hud();
    let step_hud_passed = lines.len() >= 3 && lines.iter().any(|l| l.starts_with("Score"));
    steps.push(serde_json::json!({"step":"hud","passed":step_hud_passed,"detail":format!("hud lines: {:?}", lines)}));

    serde_json::Value::Array(steps)
}
