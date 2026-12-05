# Word Snake

A language-learning snake game where the player moves a snake to eat word tokens in the right order and build a sentence.

## Language

**Sentence**:
An ordered list of words the player must collect in sequence to complete one learning round.
_Avoid_: phrase, prompt

**Word token**:
A word shown on the board that the snake can eat.
_Avoid_: bait, food, word cell

**Target**:
The next word token in the current sentence that the player must eat.
_Avoid_: correct word, next word

**Decoy**:
A wrong word token shown with the target to test word choice.
_Avoid_: distractor, wrong word, random food

**Sentence progress**:
The position in the current sentence reached by eating targets in order.
_Avoid_: word index, score progress

**Completion state**:
The state entered after the last target of a sentence is eaten, showing the full sentence and waiting for the player to continue.
_Avoid_: game over, win screen

**Session**:
One playthrough of a sentence from start to completion, including retries after crashes.
_Avoid_: round, level
