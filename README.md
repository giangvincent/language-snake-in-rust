# Word Snake

A language-learning snake game built with Rust + [macroquad](https://macroquad.rs/). Instead of eating anonymous bait, the snake eats **word tokens** in the correct order to build a sentence.

## Gameplay

- The board always shows exactly **1 target** word (the next required word) + **3 decoy** words.
- Eat the target to advance sentence progress, grow the snake, and score +1.
- Eating a decoy gives gentle feedback: score -1 (floor 0), no progress, snake does not grow, the decoy respawns, target stays.
- Completing a sentence shows the full sentence and "Sentence complete"; press **Space/Enter** to continue to the next sentence (score carries over).
- Wall or self collision resets the snake and current sentence progress; score and language are kept; a brief "Crash — try again" hint is shown.

## Languages

English is default. Switch at any time:

- `1` = English
- `2` = German
- `3` = Japanese

Switching loads sentence 1 of the selected language, resets snake/board/progress, and keeps score. Each language has a small hardcoded placeholder sentence list (content to be replaced later) and a fallback decoy pool.

## Controls

- Arrow keys: move the snake (game starts on first arrow press)
- `1`/`2`/`3`: switch language
- `Space`/`Enter`: continue after sentence completion

## Build & Run

```bash
cargo build
cargo run
```

Screenshot mode:

```bash
cargo run -- --screenshot shot.png
```

Self-test (headless logic check):

```bash
cargo run -- --self-test self-test.json
```

## Project layout

- `src/main.rs` — game state, logic, rendering, self-test harness
- `MECHANICS.md` — product spec / mechanics (source of truth)
- `GLOSSARY.md` — domain terms (Sentence, Word token, Target, Decoy, Sentence progress)
- `docs/agents/` — issue tracker / domain / triage conventions

## Known limitations

- Japanese glyph rendering may require a font with CJK support; the default macroquad font may not render them.
- Sentence content is placeholder and will be replaced later.
- No persistence, audio, menus, or difficulty progression.