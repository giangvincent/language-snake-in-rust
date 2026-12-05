// Word-snake: a snake game where the snake eats word tokens in order to
// build a sentence. Language versions: English, German, Japanese.
// Built with Rust + macroquad (0.4).
use macroquad::prelude::*;

const GRID_W: i32 = 30;
const GRID_H: i32 = 20;
const STEP_INTERVAL: f64 = 0.3;

// ---------- language data ----------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Lang {
    English,
    German,
    Japanese,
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
        // Known limitation: Japanese glyphs may require a font with CJK
        // support; the default macroquad font may not render them.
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

// ---------- game ----------


struct Game {
    lang: Lang,
    sentences: Vec<Vec<String>>,
    sentence_index: usize,
    words: Vec<String>,
    word_index: usize,
    snake: Vec<(f32, f32)>,
    dir: (f32, f32),
    target_pos: Option<(i32, i32)>,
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
        let lang = Lang::English;
        let sentences = sentences(lang);
        let words = sentences[0].clone();
        let mut g = Game {
            lang,
            sentences,
            sentence_index: 0,
            words,
            word_index: 0,
            snake: vec![(8.0, 5.0), (7.0, 5.0), (6.0, 5.0)],
            dir: (1.0, 0.0),
            target_pos: None,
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

    fn reset_snake(&mut self) {
        self.snake = vec![(8.0, 5.0), (7.0, 5.0), (6.0, 5.0)];
        self.dir = (1.0, 0.0);
        self.started = false;
        self.last_step = 0.0;
    }

    fn decoy_candidates(&self, target: &str) -> Vec<String> {
        let mut out = Vec::new();
        for s in &self.sentences {
            for w in s {
                if w != target && !out.contains(w) {
                    out.push(w.clone());
                }
            }
        }
        for w in fallback_pool(self.lang) {
            if w != target && !out.contains(&w) {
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
        self.target_pos = None;
        self.decoys.clear();
        if self.completed || self.word_index >= self.words.len() {
            return;
        }
        let target_word = self.words[self.word_index].clone();
        let mut occupied: Vec<(i32, i32)> =
            self.snake.iter().map(|c| (c.0 as i32, c.1 as i32)).collect();
        let tpos = self.random_empty_cell(&occupied);
        occupied.push(tpos);
        self.target_pos = Some(tpos);

        let candidates = self.decoy_candidates(&target_word);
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
        self.feedback = Some("Crash — try again".to_owned());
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
        // target?
        if let Some(tpos) = self.target_pos {
            if tpos == (nx, ny) {
                self.score += 1;
                self.snake.insert(0, newf); // grow
                self.word_index += 1;
                if self.word_index >= self.words.len() {
                    self.completed = true;
                    self.target_pos = None;
                    self.decoys.clear();
                    self.feedback = Some("Sentence complete".to_owned());
                    self.feedback_until = f64::INFINITY;
                    self.crash_hint = false;
                } else {
                    self.spawn_board();
                    self.feedback = Some("Correct!".to_owned());
                    self.feedback_until = 0.0;
                    self.crash_hint = false;
                }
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
            // respawn the eaten decoy on a new empty cell
            let mut occupied: Vec<(i32, i32)> =
                self.snake.iter().map(|c| (c.0 as i32, c.1 as i32)).collect();
            if let Some(tp) = self.target_pos {
                occupied.push(tp);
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
        self.lang = lang;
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
        }
        self.words = self.sentences[self.sentence_index].clone();
        self.word_index = 0;
        self.completed = false;
        self.reset_snake();
        self.spawn_board();
        self.feedback = None;
        self.feedback_until = 0.0;
        self.crash_hint = false;
    }

    fn update(&mut self) {
        if is_key_pressed(KeyCode::Key1) {
            self.switch_language(Lang::English);
        }
        if is_key_pressed(KeyCode::Key2) {
            self.switch_language(Lang::German);
        }
        if is_key_pressed(KeyCode::Key3) {
            self.switch_language(Lang::Japanese);
        }

        if self.completed {
            if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter) {
                self.continue_sentence();
            }
            return;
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

        // crash-hint timer (runs even before first arrow)
        if self.crash_hint && self.feedback.is_some() && !self.completed {
            if self.feedback_until == 0.0 {
                self.feedback_until = get_time() + 1.0;
            } else if get_time() >= self.feedback_until {
                self.feedback = None;
                self.feedback_until = 0.0;
                self.crash_hint = false;
            }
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
                return;
            }
        }

        let now = get_time();
        if now - self.last_step >= STEP_INTERVAL {
            self.last_step = now;
            self.step();
        }
    }

    #[allow(dead_code)]
    fn sentence(&self) -> String {
        self.words.join(" ")
    }

    fn hud(&self) -> Vec<String> {
        let mut lines = Vec::new();
        lines.push(format!("Score: {}", self.score));
        lines.push(format!("Language: {}", lang_name(self.lang)));
        let mut parts: Vec<String> = Vec::new();
        for (i, w) in self.words.iter().enumerate() {
            if i < self.word_index {
                parts.push(format!("[{}]", w));
            } else if i == self.word_index && !self.completed {
                parts.push(w.clone());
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
        clear_background(BLACK);
        let step_x = 800.0 / GRID_W as f32;
        let step_y = 600.0 / GRID_H as f32;
        // snake
        for (i, c) in self.snake.iter().enumerate() {
            let col = if i == 0 { RED } else { GREEN };
            let px = c.0 * step_x + 1.0;
            let py = c.1 * step_y + 1.0;
            draw_rectangle(px, py, step_x - 2.0, step_y - 2.0, col);
        }
        // target
        if let Some(tpos) = self.target_pos {
            let px = tpos.0 as f32 * step_x;
            let py = tpos.1 as f32 * step_y;
            draw_rectangle(px, py, step_x, step_y, BLUE);
            if self.word_index < self.words.len() {
                draw_text(&self.words[self.word_index], px + 2.0, py + step_y - 4.0, 14.0, WHITE);
            }
        }
        // decoys
        for (w, pos) in &self.decoys {
            let px = pos.0 as f32 * step_x;
            let py = pos.1 as f32 * step_y;
            draw_rectangle(px, py, step_x, step_y, GRAY);
            draw_text(w, px + 2.0, py + step_y - 4.0, 14.0, WHITE);
        }
        if !self.started && !self.completed {
            draw_text("Press an arrow key to start", 10.0, 570.0, 20.0, WHITE);
        }
        // hud stacked
        for (i, line) in self.hud().iter().enumerate() {
            draw_text(line, 10.0, 20.0 + i as f32 * 22.0, 20.0, WHITE);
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
    let g0 = Game::new();
    let token_count = (g0.target_pos.is_some() as i32) + g0.decoys.len() as i32;
    let mut overlap = false;
    let mut occ: Vec<(i32, i32)> = g0.snake.iter().map(|c| (c.0 as i32, c.1 as i32)).collect();
    if let Some(tp) = g0.target_pos {
        if occ.contains(&tp) {
            overlap = true;
        }
        occ.push(tp);
    }
    for (_, p) in &g0.decoys {
        if occ.contains(p) {
            overlap = true;
        }
        occ.push(*p);
    }
    let board_passed = token_count == 4 && g0.decoys.len() == 3 && g0.target_pos.is_some() && !overlap;
    steps.push(serde_json::json!({
        "step": "board",
        "passed": board_passed,
        "detail": format!("tokens={}, decoys={}, overlap={}", token_count, g0.decoys.len(), overlap)
    }));

    // steering
    let mut gs = Game::new();
    gs.started = true;
    gs.dir = (1.0, 0.0);
    gs.try_set_dir((0.0, -1.0));
    let up_ok = gs.dir == (0.0, -1.0);
    // reverse ignored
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
    g2.started = true;
    let tpos = g2.target_pos.unwrap();
    let (tx, ty) = tpos;
    let (sx, sy, dir) = if tx > 0 {
        (tx - 1, ty, (1.0, 0.0))
    } else {
        (tx + 1, ty, (-1.0, 0.0))
    };
    g2.snake = vec![(sx as f32, sy as f32)];
    g2.dir = dir;
    let score_before = g2.score;
    let wi_before = g2.word_index;
    let len_before = g2.snake.len();
    g2.step();
    let ate = g2.score == score_before + 1;
    let word_advanced = g2.word_index == wi_before + 1;
    let grew = g2.snake.len() == len_before + 1;
    let step_act_passed = ate && word_advanced && grew;
    steps.push(serde_json::json!({
        "step": "act",
        "passed": step_act_passed,
        "detail": format!("score {} -> {}, word_index {} -> {}, len {} -> {}", score_before, g2.score, wi_before, g2.word_index, len_before, g2.snake.len())
    }));

    // decoy eat
    let mut gd = Game::new();
    gd.started = true;
    let decoy = gd.decoys[0].clone();
    let (dx, dy) = decoy.1;
    let (sx, sy, dir) = if dx > 0 {
        (dx - 1, dy, (1.0, 0.0))
    } else {
        (dx + 1, dy, (-1.0, 0.0))
    };
    gd.snake = vec![(sx as f32, sy as f32)];
    gd.dir = dir;
    let score_before_d = gd.score;
    let wi_before_d = gd.word_index;
    let len_before_d = gd.snake.len();
    gd.step();
    let no_progress = gd.word_index == wi_before_d;
    let no_grow = gd.snake.len() == len_before_d;
    let board_ok_d = gd.decoys.len() == 3;
    let feedback_ok_d = gd.feedback.as_deref() == Some(&format!("Wrong: {}", decoy.0));
    let step_decoy_passed = no_progress && no_grow && board_ok_d && feedback_ok_d;
    steps.push(serde_json::json!({
        "step": "decoy",
        "passed": step_decoy_passed,
        "detail": format!("score {} -> {} (floor), progress {} -> {}, decoys {}", score_before_d, gd.score, wi_before_d, gd.word_index, gd.decoys.len())
    }));

    // collision reset
    let mut gc = Game::new();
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
    let reset_snake = gc.snake == vec![(8.0, 5.0), (7.0, 5.0), (6.0, 5.0)];
    let reset_progress = gc.word_index == 0;
    let score_kept = gc.score == score_before_c;
    let lang_kept = gc.lang == lang_before_c;
    let board_ok_c = gc.target_pos.is_some() && gc.decoys.len() == 3;
    let step_collision_passed = reset_snake && reset_progress && score_kept && lang_kept && board_ok_c;
    steps.push(serde_json::json!({
        "step": "collision",
        "passed": step_collision_passed,
        "detail": format!("snake_reset={}, progress_reset={}, score_kept={}, lang_kept={}, board_ok={}", reset_snake, reset_progress, score_kept, lang_kept, board_ok_c)
    }));

    // sentence completion
    let mut gcomp = Game::new();
    gcomp.started = true;
    let last_idx = gcomp.words.len() - 1;
    gcomp.word_index = last_idx;
    gcomp.spawn_board();
    let tpos_c = gcomp.target_pos.unwrap();
    let (txc, tyc) = tpos_c;
    let (sxc, syc, dirc) = if txc > 0 {
        (txc - 1, tyc, (1.0, 0.0))
    } else {
        (txc + 1, tyc, (-1.0, 0.0))
    };
    gcomp.snake = vec![(sxc as f32, syc as f32)];
    gcomp.dir = dirc;
    gcomp.step();
    let completed = gcomp.completed;
    let feedback_ok = gcomp.feedback.as_deref() == Some("Sentence complete");
    let step_completion_passed = completed && feedback_ok;
    steps.push(serde_json::json!({
        "step": "completion",
        "passed": step_completion_passed,
        "detail": format!("completed={}, feedback={:?}", completed, gcomp.feedback)
    }));

    // continue
    let score_before_cont = gcomp.score;
    gcomp.continue_sentence();
    let continued = !gcomp.completed && gcomp.word_index == 0;
    let snake_reset_cont = gcomp.snake == vec![(8.0, 5.0), (7.0, 5.0), (6.0, 5.0)];
    let score_kept_cont = gcomp.score == score_before_cont;
    let step_continue_passed = continued && snake_reset_cont && score_kept_cont;
    steps.push(serde_json::json!({
        "step": "continue",
        "passed": step_continue_passed,
        "detail": format!("completed={}, word_index={}, score_kept={}", gcomp.completed, gcomp.word_index, score_kept_cont)
    }));

    // language switch
    let mut gl = Game::new();
    gl.score = 5;
    gl.switch_language(Lang::German);
    let lang_ok = gl.lang == Lang::German;
    let first_sentence = gl.words == sentences(Lang::German)[0];
    let progress_reset = gl.word_index == 0;
    let score_kept_l = gl.score == 5;
    let snake_reset_l = gl.snake == vec![(8.0, 5.0), (7.0, 5.0), (6.0, 5.0)];
    let board_ok_l = gl.target_pos.is_some() && gl.decoys.len() == 3;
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
