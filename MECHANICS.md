# Word Snake — Mechanics (Product Spec)

Source of truth for product rules: this file (+ `GLOSSARY.md` for terms).
`craft.json` is build/check history only (machine-generated evidence, not the spec).

## Goal

Teach language by having the player eat word tokens in order to build a sentence.

## Languages

- English is the default/first playable version.
- German and Japanese are selectable.
- Language switch keys: `1` = English, `2` = German, `3` = Japanese.
- Switching language loads sentence 1 of that language, resets the snake/board/sentence progress, and keeps score.

## Sentences

- Each language has a small hardcoded list of simple sentences (bundled in code).
- Sentence content is a placeholder for now and will be defined later.
- After a sentence is completed, load the next sentence in the same language; score carries over.

## Board / Tokens (Mode A)

- The board shows exactly 4 word tokens: 1 target + 3 decoys.
- Target = the next required word in the current sentence.
- Decoys come from other words in the same language's sentence list (excluding the current target). If there are not enough candidates, use a small built-in per-language fallback pool.
- Place tokens on empty cells (not on the snake).

## Core Loop

- Controls: arrow keys move the snake. Space/Enter continues after sentence completion.
- Game starts on first arrow key press.
- Step movement: one grid step at most every `step interval` (see Values).

### Correct eat (target)

- Score +1.
- Snake grows by 1.
- Advance sentence progress to the next word.
- Refresh decoys for the new target.
- Place the new target on a new random empty cell.

### Wrong eat (decoy)

- No sentence progress.
- Score -1 (floor 0).
- Snake does not grow.
- The eaten decoy respawns.
- The target stays.

### Sentence completion

- When the last target word is eaten, show a completion state: full sentence + "Sentence complete" (or "Correct!").
- Continue only when the player presses Space/Enter (learner-paced).
- Then load the next sentence in the same language; keep score.

### Collision

- On wall or self collision: reset snake to start position/length/direction, reset sentence progress to the start of the current sentence, respawn 1 target + 3 decoys.
- Keep score and language.
- Show a brief "Crash — try again" HUD hint (~1s).

## HUD

- Show: score, language, sentence line with eaten words marked and the current target highlighted (e.g. `[the] [cat] sat ...`), and short feedback (`Wrong: <word>`, `Correct!`, crash/completion hints).
- HUD lines must not overlap.

## Values (current defaults)

- Grid: 30 x 20 cells (800x600 window).
- Step interval: 0.3 s.
- Start snake: length 3, moving right.

## Known implementation gaps (current code)

- Board currently mixes random food + sentence word-cells; wrong word-cell can be removed forever (can block sentence). Must follow Mode A rules above.
- HUD lines overlap (drawn at same y).
- Direction guard prevents normal turning.
- Language data exists (EN/DE/JA) but no language switching.
- No sentence-completion state / next-sentence flow.
- Japanese text may need a font that supports it.
- Mechanics behavior is not runtime-verified against this spec (`craft.json` notes this).
