// Word-snake: a snake game where the snake eats word tokens in order to
// build a sentence. Language versions: English, German, Japanese.
// Built with Rust + macroquad (0.4).
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

const GRID_W: i32 = 20;
const GRID_H: i32 = 12;
const CELL: f32 = 40.0;

// ---------- colors (Pixel Art / arcade palette) ----------
const BG: Color = Color { r: 15.0 / 255.0, g: 23.0 / 255.0, b: 42.0 / 255.0, a: 1.0 };
const PANEL: Color = Color { r: 31.0 / 255.0, g: 24.0 / 255.0, b: 41.0 / 255.0, a: 1.0 };
const PRIMARY: Color = Color { r: 220.0 / 255.0, g: 38.0 / 255.0, b: 38.0 / 255.0, a: 1.0 };
const SECONDARY: Color = Color { r: 37.0 / 255.0, g: 99.0 / 255.0, b: 235.0 / 255.0, a: 1.0 };
const ACCENT: Color = Color { r: 34.0 / 255.0, g: 197.0 / 255.0, b: 94.0 / 255.0, a: 1.0 };
const FG: Color = Color { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };
const MUTED: Color = Color { r: 148.0 / 255.0, g: 163.0 / 255.0, b: 184.0 / 255.0, a: 1.0 };
const FUTURE_BG: Color = Color { r: 71.0 / 255.0, g: 85.0 / 255.0, b: 105.0 / 255.0, a: 1.0 };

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
    // (sentence word index, position)
    word_tokens: Vec<(usize, (i32, i32))>,
    decoys: Vec<(String, (i32, i32))>,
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


    fn decoy_candidates(&self, _target: &str) -> Vec<String> {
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

    fn random_empty_cell(&self, occupied: &[(i32, i32)]) -> (i32, i32) {
        loop {
            let x = rand::gen_range(0, GRID_W);
            let y = rand::gen_range(0, GRID_H);
            if !occupied.contains(&(x, y)) {
                return (x, y);
            }
        }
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
        for (i, _w) in self.words.iter().enumerate() {
            let pos = self.random_empty_cell(&occupied);
            occupied.push(pos);
            self.word_tokens.push((i, pos));
        }
        // decoys
        let candidates = self.decoy_candidates("");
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
            let pos = self.random_empty_cell(&occupied);
            occupied.push(pos);
            self.decoys.push((w, pos));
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
        if let Some(pos_i) = self.word_tokens.iter().position(|(_, p)| *p == (nx, ny)) {
            let (idx, _) = self.word_tokens[pos_i];
            let word = self.words[idx].clone();
            if idx == self.word_index {
                // correct eat
                self.score += 1;
                self.snake.insert(0, newf); // grow
                self.word_tokens.remove(pos_i);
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
                // wrong order: treat as wrong eat
                self.score = (self.score - 1).max(0);
                self.word_tokens.remove(pos_i);
                self.snake.pop();
                self.snake.insert(0, newf);
                // respawn same sentence word
                let mut occupied: Vec<(i32, i32)> =
                    self.snake.iter().map(|c| (c.0 as i32, c.1 as i32)).collect();
                for (_, p) in &self.word_tokens {
                    occupied.push(*p);
                }
                for (_, p) in &self.decoys {
                    occupied.push(*p);
                }
                let pos = self.random_empty_cell(&occupied);
                self.word_tokens.push((idx, pos));
                self.feedback = Some(format!("Wrong: {}", word));
                self.feedback_until = 0.0;
                self.crash_hint = false;
                return true;
            }
        }
        // decoy?
        if let Some(i) = self.decoys.iter().position(|(_, pos)| *pos == (nx, ny)) {
            let word = self.decoys[i].0.clone();
            self.score = (self.score - 1).max(0);
            self.decoys.remove(i);
            self.snake.pop();
            self.snake.insert(0, newf);
            let mut occupied: Vec<(i32, i32)> =
                self.snake.iter().map(|c| (c.0 as i32, c.1 as i32)).collect();
            for (_, p) in &self.word_tokens {
                occupied.push(*p);
            }
            for (_, p) in &self.decoys {
                occupied.push(*p);
            }
            let pos = self.random_empty_cell(&occupied);
            self.decoys.push((word.clone(), pos));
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
        if clicked {
            if self.in_rect(300.0, 250.0, 200.0, 44.0) {
                self.start_play();
            }
            if self.in_rect(300.0, 304.0, 200.0, 44.0) {
                self.screen = Screen::HowToPlay;
            }
            if self.in_rect(300.0, 358.0, 200.0, 44.0) {
                self.screen = Screen::Settings;
            }
            for (i, x) in [250.0f32, 340.0, 430.0].iter().enumerate() {
                if self.in_rect(*x, 430.0, 70.0, 34.0) {
                    self.settings.lang = i;
                    save_settings(&self.settings);
                    self.lang = lang_from_index(i);
                }
            }
        }
        if is_key_pressed(KeyCode::Key1) {
            self.settings.lang = 0;
            save_settings(&self.settings);
            self.lang = Lang::English;
        }
        if is_key_pressed(KeyCode::Key2) {
            self.settings.lang = 1;
            save_settings(&self.settings);
            self.lang = Lang::German;
        }
        if is_key_pressed(KeyCode::Key3) {
            self.settings.lang = 2;
            save_settings(&self.settings);
            self.lang = Lang::Japanese;
        }
    }

    fn update_howto(&mut self) {
        let clicked = is_mouse_button_pressed(MouseButton::Left);
        if clicked && self.in_rect(300.0, 500.0, 200.0, 44.0) {
            self.screen = Screen::Title;
        }
        if is_key_pressed(KeyCode::Escape) {
            self.screen = Screen::Title;
        }
    }

    fn update_settings(&mut self) {
        let clicked = is_mouse_button_pressed(MouseButton::Left);
        if clicked {
            for (i, x) in [220.0f32, 320.0, 420.0].iter().enumerate() {
                if self.in_rect(*x, 260.0, 80.0, 40.0) {
                    self.settings.speed = i;
                    save_settings(&self.settings);
                }
            }
            if self.in_rect(300.0, 320.0, 200.0, 40.0) {
                self.settings.sound = !self.settings.sound;
                save_settings(&self.settings);
            }
            if self.in_rect(300.0, 420.0, 200.0, 44.0) {
                self.screen = Screen::Title;
            }
        }
        if is_key_pressed(KeyCode::Escape) {
            self.screen = Screen::Title;
        }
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
        if is_key_pressed(KeyCode::Key1) {
            self.switch_language(Lang::English);
        }
        if is_key_pressed(KeyCode::Key2) {
            self.switch_language(Lang::German);
        }
        if is_key_pressed(KeyCode::Key3) {
            self.switch_language(Lang::Japanese);
        }
        if is_key_pressed(KeyCode::Left) {
            self.try_set_dir((-1.0, 0.0));
        }
        if is_key_pressed(KeyCode::Right) {
            self.try_set_dir((1.0, 0.0));
        }
        if is_key_pressed(KeyCode::Up) {
            self.try_set_dir((0.0, -1.0));
        }
        if is_key_pressed(KeyCode::Down) {
            self.try_set_dir((0.0, 1.0));
        }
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
                    if self.feedback_until == 0.0 {
                        self.feedback_until = get_time() + 1.0;
                    } else if get_time() >= self.feedback_until {
                        self.feedback = None;
                        self.feedback_until = 0.0;
                        self.crash_hint = false;
                    }
                }
                return;
            }
        }
        if self.crash_hint && self.feedback.is_some() {
            if self.feedback_until == 0.0 {
                self.feedback_until = get_time() + 1.0;
            } else if get_time() >= self.feedback_until {
                self.feedback = None;
                self.feedback_until = 0.0;
                self.crash_hint = false;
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
        if clicked && self.in_rect(300.0, 470.0, 200.0, 44.0) {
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
        let c = if hover {
            Color { r: (base.r + 0.15).min(1.0), g: (base.g + 0.15).min(1.0), b: (base.b + 0.15).min(1.0), a: 1.0 }
        } else {
            base
        };
        draw_rectangle(x, y, w, h, c);
        draw_rectangle_lines(x, y, w, h, 2.0, FG);
        let tw = label.len() as f32 * 9.0;
        draw_text(label, x + (w - tw) / 2.0, y + h / 2.0 + 6.0, 20.0, FG);
    }

    fn draw_title(&self) {
        draw_text("WORD SNAKE", 230.0, 120.0, 48.0, ACCENT);
        draw_text("Collect the words in order to build a sentence", 150.0, 160.0, 18.0, MUTED);
        self.draw_button(300.0, 250.0, 200.0, 44.0, "PLAY", PRIMARY);
        self.draw_button(300.0, 304.0, 200.0, 44.0, "HOW TO PLAY", SECONDARY);
        self.draw_button(300.0, 358.0, 200.0, 44.0, "SETTINGS", PANEL);
        draw_text("Language:", 230.0, 420.0, 20.0, FG);
        let labels = ["EN", "DE", "JA"];
        for (i, x) in [250.0f32, 340.0, 430.0].iter().enumerate() {
            let base = if self.settings.lang == i { ACCENT } else { PANEL };
            self.draw_button(*x, 430.0, 70.0, 34.0, labels[i], base);
        }
        if self.tutorial_overlay {
            draw_rectangle(80.0, 120.0, 640.0, 360.0, Color { r: 0.0, g: 0.0, b: 0.0, a: 0.85 });
            draw_rectangle_lines(80.0, 120.0, 640.0, 360.0, 2.0, ACCENT);
            draw_text("Welcome to Word Snake!", 220.0, 170.0, 28.0, ACCENT);
            let lines = [
                "All sentence words are scattered on the board.",
                "Collect them in order to complete the sentence.",
                "Decoys cost 1 point (min 0).",
                "Arrow keys move. 1/2/3 switch language.",
                "Crashes reset the sentence, keep score.",
            ];
            for (i, l) in lines.iter().enumerate() {
                draw_text(l, 120.0, 220.0 + i as f32 * 32.0, 20.0, FG);
            }
            draw_text("Click or press any key to start", 230.0, 440.0, 20.0, MUTED);
        }
    }

    fn draw_howto(&self) {
        draw_text("HOW TO PLAY", 280.0, 80.0, 40.0, ACCENT);
        let lines = [
            "1. Read the sentence in the HUD.",
            "2. All sentence words are on the board.",
            "3. Collect them in order (highlighted target).",
            "4. Decoys cost 1 point (min 0).",
            "5. Complete sentence -> Space/Enter.",
            "6. 1/2/3 switch English/German/Japanese.",
            "7. Crashes reset sentence, keep score.",
        ];
        for (i, l) in lines.iter().enumerate() {
            draw_text(l, 120.0, 150.0 + i as f32 * 34.0, 20.0, FG);
        }
        self.draw_button(300.0, 500.0, 200.0, 44.0, "BACK", SECONDARY);
    }

    fn draw_settings(&self) {
        draw_text("SETTINGS", 300.0, 80.0, 40.0, ACCENT);
        draw_text("Speed", 300.0, 230.0, 24.0, FG);
        let speed_labels = ["SLOW", "NORMAL", "FAST"];
        for (i, x) in [220.0f32, 320.0, 420.0].iter().enumerate() {
            let base = if self.settings.speed == i { ACCENT } else { PANEL };
            self.draw_button(*x, 260.0, 80.0, 40.0, speed_labels[i], base);
        }
        draw_text("Sound", 300.0, 300.0, 24.0, FG);
        let snd = if self.settings.sound { "ON" } else { "OFF" };
        self.draw_button(300.0, 320.0, 200.0, 40.0, snd, if self.settings.sound { ACCENT } else { PANEL });
        self.draw_button(300.0, 420.0, 200.0, 44.0, "BACK", SECONDARY);
    }

    fn draw_playing(&self) {
        let sx = CELL;
        let sy = CELL;
        // snake
        for (i, c) in self.snake.iter().enumerate() {
            let px = c.0 * sx + 2.0;
            let py = c.1 * sy + 2.0;
            let body = if i == 0 { ACCENT } else { Color { r: 34.0/255.0, g: 139.0/255.0, b: 34.0/255.0, a: 1.0 } };
            draw_rectangle(px, py, sx - 4.0, sy - 4.0, body);
            draw_rectangle(px + (sx - 4.0) * 0.35, py + (sy - 4.0) * 0.35, 4.0, 4.0, Color { r: 250.0/255.0, g: 204.0/255.0, b: 21.0/255.0, a: 1.0 });
            if i == 0 {
                let tx = c.0 * sx + sx / 2.0 + self.dir.0 * sx * 0.6;
                let ty = c.1 * sy + sy / 2.0 + self.dir.1 * sy * 0.6;
                draw_rectangle(tx, ty, 4.0, 4.0, PRIMARY);
            }
        }
        // sentence word tokens
        for (idx, pos) in &self.word_tokens {
            let px = pos.0 as f32 * sx;
            let py = pos.1 as f32 * sy;
            let is_target = *idx == self.word_index;
            let bg = if is_target { SECONDARY } else { FUTURE_BG };
            draw_rectangle(px + 2.0, py + 2.0, sx - 4.0, sy - 4.0, bg);
            draw_rectangle_lines(px + 2.0, py + 2.0, sx - 4.0, sy - 4.0, 2.0, if is_target { ACCENT } else { MUTED });
            draw_text(&self.words[*idx], px + 6.0, py + sy - 10.0, 20.0, FG);
        }
        // decoys
        for (w, pos) in &self.decoys {
            let px = pos.0 as f32 * sx;
            let py = pos.1 as f32 * sy;
            draw_rectangle(px + 2.0, py + 2.0, sx - 4.0, sy - 4.0, PANEL);
            draw_rectangle_lines(px + 2.0, py + 2.0, sx - 4.0, sy - 4.0, 2.0, MUTED);
            draw_text(w, px + 6.0, py + sy - 10.0, 20.0, FG);
        }
        if !self.started && !self.completed {
            draw_text("Press an arrow key to start", 230.0, 470.0, 20.0, FG);
        }
        // hud panel (bottom)
        draw_rectangle(0.0, 480.0, 800.0, 120.0, Color { r: 0.0, g: 0.0, b: 0.0, a: 0.7 });
        for (i, line) in self.hud().iter().enumerate() {
            draw_text(line, 10.0, 500.0 + i as f32 * 20.0, 18.0, FG);
        }
        if self.tutorial_overlay {
            draw_rectangle(80.0, 120.0, 640.0, 360.0, Color { r: 0.0, g: 0.0, b: 0.0, a: 0.88 });
            draw_rectangle_lines(80.0, 120.0, 640.0, 360.0, 2.0, ACCENT);
            draw_text("How to Play", 300.0, 160.0, 28.0, ACCENT);
            let lines = [
                "All sentence words are on the board.",
                "Collect them in order (highlighted target).",
                "Decoys cost 1 point (min 0).",
                "Arrows move. 1/2/3 switch language.",
                "Crashes reset sentence, keep score.",
            ];
            for (i, l) in lines.iter().enumerate() {
                draw_text(l, 120.0, 210.0 + i as f32 * 30.0, 20.0, FG);
            }
            draw_text("Click or press any key", 260.0, 440.0, 20.0, MUTED);
        }
    }

    fn draw_complete(&self) {
        self.draw_playing_board_only();
        draw_rectangle(0.0, 0.0, 800.0, 600.0, Color { r: 0.0, g: 0.0, b: 0.0, a: 0.6 });
        draw_rectangle(180.0, 150.0, 440.0, 300.0, PANEL);
        draw_rectangle_lines(180.0, 150.0, 440.0, 300.0, 2.0, ACCENT);
        draw_text("Sentence Complete!", 260.0, 200.0, 32.0, ACCENT);
        draw_text(&self.words.join(" "), 200.0, 250.0, 20.0, FG);
        draw_text(&format!("Score: {}", self.score), 330.0, 290.0, 24.0, FG);
        if self.sentence_index + 1 < self.sentences.len() {
            draw_text(
                &format!("Next: {}", self.sentences[self.sentence_index + 1].join(" ")),
                200.0,
                330.0,
                18.0,
                MUTED,
            );
        }
        draw_text("Press Space/Enter to continue", 230.0, 380.0, 20.0, FG);
        self.draw_button(300.0, 470.0, 200.0, 44.0, "CONTINUE", PRIMARY);
    }

    fn draw_playing_board_only(&self) {
        let sx = CELL;
        let sy = CELL;
        for (i, c) in self.snake.iter().enumerate() {
            let px = c.0 * sx + 2.0;
            let py = c.1 * sy + 2.0;
            let body = if i == 0 { ACCENT } else { Color { r: 34.0/255.0, g: 139.0/255.0, b: 34.0/255.0, a: 1.0 } };
            draw_rectangle(px, py, sx - 4.0, sy - 4.0, body);
            draw_rectangle(px + (sx - 4.0) * 0.35, py + (sy - 4.0) * 0.35, 4.0, 4.0, Color { r: 250.0/255.0, g: 204.0/255.0, b: 21.0/255.0, a: 1.0 });
            if i == 0 {
                let tx = c.0 * sx + sx / 2.0 + self.dir.0 * sx * 0.6;
                let ty = c.1 * sy + sy / 2.0 + self.dir.1 * sy * 0.6;
                draw_rectangle(tx, ty, 4.0, 4.0, PRIMARY);
            }
        }
        for (idx, pos) in &self.word_tokens {
            let px = pos.0 as f32 * sx;
            let py = pos.1 as f32 * sy;
            let is_target = *idx == self.word_index;
            let bg = if is_target { SECONDARY } else { FUTURE_BG };
            draw_rectangle(px + 2.0, py + 2.0, sx - 4.0, sy - 4.0, bg);
            draw_text(&self.words[*idx], px + 6.0, py + sy - 10.0, 20.0, FG);
        }
        for (w, pos) in &self.decoys {
            let px = pos.0 as f32 * sx;
            let py = pos.1 as f32 * sy;
            draw_rectangle(px + 2.0, py + 2.0, sx - 4.0, sy - 4.0, PANEL);
            draw_text(w, px + 6.0, py + sy - 10.0, 20.0, FG);
        }
    }
}

// ---------- entry ----------

fn window_conf() -> Conf {
    Conf {
        window_title: "Word Snake".to_owned(),
        window_width: 800,
        window_height: 600,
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

    // move
    let mut g = Game::new();
    g.screen = Screen::Playing;
    let before = g.snake[0];
    let moved = g.step();
    let after = g.snake[0];
    let step_move_passed = moved && (after.0 != before.0 || after.1 != before.1);
    steps.push(serde_json::json!({
        "step": "move",
        "passed": step_move_passed,
        "detail": format!("snake head moved from ({:.1},{:.1}) to ({:.1},{:.1})", before.0, before.1, after.0, after.1)
    }));

    // board invariants
    let mut g0 = Game::new();
    g0.screen = Screen::Playing;
    let token_count = g0.word_tokens.len() as i32 + g0.decoys.len() as i32;
    let mut overlap = false;
    let mut occ: Vec<(i32, i32)> = g0.snake.iter().map(|c| (c.0 as i32, c.1 as i32)).collect();
    for (_, p) in &g0.word_tokens {
        if occ.contains(p) { overlap = true; }
        occ.push(*p);
    }
    for (_, p) in &g0.decoys {
        if occ.contains(p) { overlap = true; }
        occ.push(*p);
    }
    let board_passed = token_count == (g0.words.len() as i32 + 3) && g0.word_tokens.len() == g0.words.len() && g0.decoys.len() == 3 && !overlap;
    steps.push(serde_json::json!({
        "step": "board",
        "passed": board_passed,
        "detail": format!("tokens={}, words={}, decoys={}, overlap={}", token_count, g0.words.len(), g0.decoys.len(), overlap)
    }));

    // steering
    let mut gs = Game::new();
    gs.screen = Screen::Playing;
    gs.started = true;
    gs.dir = (1.0, 0.0);
    gs.try_set_dir((0.0, -1.0));
    let up_ok = gs.dir == (0.0, -1.0);
    gs.dir = (1.0, 0.0);
    gs.try_set_dir((-1.0, 0.0));
    let reverse_ignored = gs.dir == (1.0, 0.0);
    let steer_passed = up_ok && reverse_ignored;
    steps.push(serde_json::json!({
        "step": "steering",
        "passed": steer_passed,
        "detail": format!("up_ok={}, reverse_ignored={}", up_ok, reverse_ignored)
    }));

    // correct eat (act)
    let mut g2 = Game::new();
    g2.screen = Screen::Playing;
    g2.started = true;
    let tpos = g2.word_tokens.iter().find(|(i, _)| *i == 0).unwrap().1;
    let (tx, ty) = tpos;
    let (sx, sy, dir) = if tx > 0 { (tx - 1, ty, (1.0, 0.0)) } else { (tx + 1, ty, (-1.0, 0.0)) };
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
    let step_act_passed = ate && word_advanced && grew && token_removed;
    steps.push(serde_json::json!({
        "step": "act",
        "passed": step_act_passed,
        "detail": format!("score {} -> {}, word_index {} -> {}, len {} -> {}, tokens {} -> {}", score_before, g2.score, wi_before, g2.word_index, len_before, g2.snake.len(), tokens_before, g2.word_tokens.len())
    }));

    // decoy eat
    let mut gd = Game::new();
    gd.screen = Screen::Playing;
    gd.started = true;
    let decoy = gd.decoys[0].clone();
    let (dx, dy) = decoy.1;
    let (sx, sy, dir) = if dx > 0 { (dx - 1, dy, (1.0, 0.0)) } else { (dx + 1, dy, (-1.0, 0.0)) };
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
    let step_decoy_passed = no_progress && no_grow && board_ok_d && tokens_same && feedback_ok_d;
    steps.push(serde_json::json!({
        "step": "decoy",
        "passed": step_decoy_passed,
        "detail": format!("score {} -> {}, progress {} -> {}, decoys {}, tokens {}", score_before_d, gd.score, wi_before_d, gd.word_index, gd.decoys.len(), gd.word_tokens.len())
    }));

    // wrong-order eat (future word)
    let mut gwo = Game::new();
    gwo.screen = Screen::Playing;
    gwo.started = true;
    // pick a future word token (index 1) if exists
    if gwo.words.len() > 1 {
        let fut = gwo.word_tokens.iter().find(|(i, _)| *i == 1).unwrap().1;
        let (fx, fy) = fut;
        let (sx, sy, dir) = if fx > 0 { (fx - 1, fy, (1.0, 0.0)) } else { (fx + 1, fy, (-1.0, 0.0)) };
        gwo.snake = vec![(sx as f32, sy as f32)];
        gwo.dir = dir;
        let wi_before = gwo.word_index;
        let tokens_before = gwo.word_tokens.len();
        gwo.step();
        let no_progress = gwo.word_index == wi_before;
        let token_count_same = gwo.word_tokens.len() == tokens_before;
        let wrong_passed = no_progress && token_count_same;
        steps.push(serde_json::json!({
            "step": "wrong_order",
            "passed": wrong_passed,
            "detail": format!("progress {} -> {}, tokens {} -> {}", wi_before, gwo.word_index, tokens_before, gwo.word_tokens.len())
        }));
    }

    // collision reset
    let mut gc = Game::new();
    gc.screen = Screen::Playing;
    gc.started = true;
    gc.snake = vec![
        ((GRID_W - 1) as f32, 5.0),
        ((GRID_W - 2) as f32, 5.0),
        ((GRID_W - 3) as f32, 5.0),
    ];
    gc.dir = (1.0, 0.0);
    let score_before_c = gc.score;
    let lang_before_c = gc.lang;
    gc.step();
    let reset_snake = gc.snake == vec![(5.0, 5.0), (4.0, 5.0), (3.0, 5.0)];
    let reset_progress = gc.word_index == 0;
    let score_kept = gc.score == score_before_c;
    let lang_kept = gc.lang == lang_before_c;
    let board_ok_c = gc.word_tokens.len() == gc.words.len() && gc.decoys.len() == 3;
    let step_collision_passed = reset_snake && reset_progress && score_kept && lang_kept && board_ok_c;
    steps.push(serde_json::json!({
        "step": "collision",
        "passed": step_collision_passed,
        "detail": format!("snake_reset={}, progress_reset={}, score_kept={}, lang_kept={}, board_ok={}", reset_snake, reset_progress, score_kept, lang_kept, board_ok_c)
    }));

    // sentence completion
    let mut gcomp = Game::new();
    gcomp.screen = Screen::Playing;
    gcomp.started = true;
    let last_idx = gcomp.words.len() - 1;
    gcomp.word_index = last_idx;
    // remove all but last token to simulate progress
    gcomp.word_tokens.retain(|(i, _)| *i == last_idx);
    // place last token
    if gcomp.word_tokens.is_empty() {
        let pos = (2i32, 2i32);
        gcomp.word_tokens.push((last_idx, pos));
    }
    let tpos_c = gcomp.word_tokens[0].1;
    let (txc, tyc) = tpos_c;
    let (sxc, syc, dirc) = if txc > 0 { (txc - 1, tyc, (1.0, 0.0)) } else { (txc + 1, tyc, (-1.0, 0.0)) };
    gcomp.snake = vec![(sxc as f32, syc as f32)];
    gcomp.dir = dirc;
    gcomp.step();
    let completed = gcomp.completed;
    let screen_complete = gcomp.screen == Screen::Complete;
    let feedback_ok = gcomp.feedback.as_deref() == Some("Sentence complete");
    let step_completion_passed = completed && screen_complete && feedback_ok;
    steps.push(serde_json::json!({
        "step": "completion",
        "passed": step_completion_passed,
        "detail": format!("completed={}, screen_complete={}, feedback={:?}", completed, screen_complete, gcomp.feedback)
    }));

    // continue
    let score_before_cont = gcomp.score;
    gcomp.continue_sentence();
    let continued = !gcomp.completed && gcomp.word_index == 0 && gcomp.screen == Screen::Playing;
    let snake_reset_cont = gcomp.snake == vec![(5.0, 5.0), (4.0, 5.0), (3.0, 5.0)];
    let score_kept_cont = gcomp.score == score_before_cont;
    let tokens_spawned = gcomp.word_tokens.len() == gcomp.words.len();
    let step_continue_passed = continued && snake_reset_cont && score_kept_cont && tokens_spawned;
    steps.push(serde_json::json!({
        "step": "continue",
        "passed": step_continue_passed,
        "detail": format!("completed={}, word_index={}, screen={:?}, score_kept={}, tokens={}", gcomp.completed, gcomp.word_index, gcomp.screen, score_kept_cont, gcomp.word_tokens.len())
    }));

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
    let step_lang_passed = lang_ok && first_sentence && progress_reset && score_kept_l && snake_reset_l && board_ok_l;
    steps.push(serde_json::json!({
        "step": "language",
        "passed": step_lang_passed,
        "detail": format!("lang_ok={}, first_sentence={}, progress_reset={}, score_kept={}, snake_reset={}, board_ok={}", lang_ok, first_sentence, progress_reset, score_kept_l, snake_reset_l, board_ok_l)
    }));

    // hud
    let g3 = Game::new();
    let lines = g3.hud();
    let step_hud_passed = lines.len() >= 3 && lines.iter().any(|l| l.starts_with("Score"));
    steps.push(serde_json::json!({
        "step": "hud",
        "passed": step_hud_passed,
        "detail": format!("hud lines: {:?}", lines)
    }));

    serde_json::Value::Array(steps)
}
