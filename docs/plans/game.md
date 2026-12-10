# Plan: BioNet Game — the whole book as a playable campaign

Status: decision-complete plan for the coordinator and for the executor lanes named in §17. Author: Opus learning-experience and game designer, 2026-11-13. This file is the only output; nothing else was edited.

Inputs read: `docs/plans/tutorial.md` (78 lessons, §8 coverage, §10 Tutorial UI, §11 waves, rulings), `docs/plans/book-gap.md` (Appendix A, 125 items), `docs/plans/learn.md` (lesson runner, panel, HUD, celebration, progress, headless shots), `docs/plans/ui-polish.md` (tokens, icons, widgets, animations, reduce motion, shot harness), `docs/plans/l-lessonfmt.md` (lesson format extensions; frozen types D-F1), `BioNet-book-instruments/docs/plans/l-instruments.md`, the book `tutorial/nnBook2015_main.pdf` (ToC checked), and PiSim's game layer (`/mnt/c/code/PSM`: `docs/QUEST_FORMAT.md`, `crates/pisim/src/progress.rs`, `ui/quest.rs`, `ui/progress_ui.rs`).
Not a source (coordinator ruling): `tutorial/SimTut.html` (a generated test page). Nothing in this plan is taken from it. Every content idea below comes from the book (with page refs) or from the tutorial plan, and every mechanic from PiSim.

---

## 0. Summary

**Goal.** The book (Maida, *Brain Simulation*, 292 pp.) becomes a game campaign inside BioNet. Every lesson of the tutorial is a **level**. Each book chapter is a **world** on a map. Each world ends in a **boss level**, a capstone experiment that combines the chapter. Short **labs** and **mini-games** cover what the lessons treat only as reading. **Badges** reward book milestones and sandbox discoveries. **Daily practice** brings back quiz items and misconceptions with spaced repetition. The book itself becomes **the Reference**: a panel that every level links to, with page numbers. Students who like to read can still use the plain course map. Students who like games get stars, XP, ranks and a map, all on the same lessons.

**Key decisions (made; do not revisit).**

| # | Decision | Why |
|---|---|---|
| G-D1 | **Separate data tree `game/**`**, owned by a new lane L-game-content. It references tutorial lessons by id and never edits `tutorial/**` or `lessons/**`. No lesson-format change is needed. | `Lesson` has `deny_unknown_fields`, and l-lessonfmt D-F1 freezes several types. Game balance (stars, hints, XP) changes often and must not churn curriculum files owned by four unit lanes. One owner for all game data keeps merges clean. |
| G-D2 | **Bosses are ordinary lesson files** (`game/bosses/<id>/lesson.json`, schema 1 + l-lessonfmt extensions), played by the existing runner and checked like any lesson. | Reuses the runner, grading, HUD, demo, celebration and the checkers. No second "level engine". |
| G-D3 | **Stars never block anything.** No world, level, boss or badge is locked by stars or XP. Prerequisites are *suggestions* ("soft locks") with a "Play anyway" button. The only real blocks are technical (content not shipped, or Julia missing), exactly as tutorial T-D5 and §10.8. | Fairness for novices; mastery learning; tutorial §2.3 and T-D5. |
| G-D4 | **Stars come from objective criteria of one attempt** (Finished / Scientist / Master, §4). Hints and "Show me the answer" are always available. Using them can only lower the *Master* star of *that attempt*. Replays keep the best result. | PiSim's rule, made gentler: completion always earns a star. |
| G-D5 | **XP is derived, never stored as a running total.** `xp(profile, campaign)` recomputes it from best results and first-time events, so it cannot be farmed by repeating one thing. Only a per-day XP log is stored (for the weekly class board). | PiSim `Profile::xp`. |
| G-D6 | **Per-profile learner data.** Several local profiles per machine (classroom PCs). The learn/tutorial `progress.json` moves into a per-profile folder; its schema is unchanged. No network, ever. Class boards are built from local profiles plus files the teacher imports. | Shared classroom PCs; privacy for minors. |
| G-D7 | **The game layer can be switched off** (Settings, "Game features"). Off = no stars, XP, banners, streaks or map. The tutorial course map and the lessons stay as they are. A teacher can force it on or off for a class. | Some learners and teachers do not want gamification. No dark patterns. |
| G-D8 | **Animations are time-boxed and obey reduce motion** (ui-polish D8, §17). The map never animates while idle. No sounds (BioNet has no audio). | ui-polish repaint policy and accessibility. |
| G-D9 | **The book is "the Reference".** L-tutorial-ui labels its reader tab `Reference`. Every level card, HUD and celebration has a `Reference, pp. X–Y` link. | User request. |
| G-D10 | **Mini-games are data, not code per item.** Four kinds (`sequence`, `hotspot_hunt`, `spot_the_slip`, `estimate`), each implemented once in the app, authored as JSON in `game/minigames/`. | Same idea as tutorial T-D3 (widgets as data). |
| G-D11 | **No timed pressure by default.** Time Trials exist only as an opt-in replay mode after a level is finished. They give medals, never stars. Constraint objectives ("solve in ≤ 3 runs") are bonus medals or part of a boss's Master star. | Anxiety-free first plays. |

**In numbers.**

| | Count |
|---|---|
| Worlds | 8 (W0–W7, book order) + the Summit (one finale level) |
| Levels (tutorial lessons) | 78 |
| Boss levels | 8 (B1–B7, one per chapter, + Finale) |
| Bonus lab levels (existing `lessons/*`) | 12 now (00–06, 10–13, 17) + 2 planned (14, 15 cable) |
| Stub labs (book parts that the tutorial only reads) | 7 |
| Mini-games | 4 kinds; 22 `sequence` (book listings), 3 `hotspot_hunt`, 16 `spot_the_slip` (errata), 9 `estimate` |
| Badges | 72 (32 campaign/book, 9 practice, 12 codex, 19 sandbox discoveries of which 12 hidden) |
| Ranks | 10, "Ion Channel Apprentice" → "Cable Master" |
| Review items | 156 tutorial quiz questions + boss/lab quizzes + 78 misconception cards + 16 errata items + prediction replays |
| New lanes | L-game-content, L-game-app, L-game-qa, L-game-docs (§17) |

---

## 1. Ground rules

### 1.1 Fairness and pedagogy (every lane)
1. **Progress is never blocked by performance.** No star, XP, rank or badge requirement on anything (G-D3).
2. **Help is always one click away.** "Need a hint?" and "Show me the answer" (learn §12.7) stay. The game only *labels* them ("The Master star needs at most 1 hint"). It never hides them.
3. **Every reward is for real learning:** finishing, predicting right, solving without help, remembering after days, discovering something in the sandbox. Nothing rewards clicking, idling or logging in. Streak days count only when a level, a review session (≥ 3 items) or a daily experiment is finished (PiSim `progress.rs` rule).
4. **No dark patterns.** No loss framing ("You will lose…"), no countdowns on first plays, no nagging, no fake scarcity, no pay, no ads, no data leaving the machine. A missed day says "Fresh start", never "streak lost". Freezes cover missed days automatically.
5. **Wrong is fine.** Wrong predictions earn no XP but are never punished. They feed the review deck (misconception cards, §10), which is the point of predicting.
6. **Competition is opt-in.** The class board is off by default. A teacher turns it on per class. A student chooses to appear (§12.3).
7. **Same content for everyone.** Map players and list players run the same lessons. The game adds goals, never content walls.

### 1.2 Voice and writing level
- Learner-facing game text is for ages ~12–15 and up: short sentences, "you" voice, friendly and calm. Same lint as tutorial §1.1: mean ≤ 12.5 words per sentence, none > 30 words. Applied by `bionet-game-check::writing_level` to every string in `game/**`, and by `game::copy::tests::copy_lint` to Rust string literals in `src/game/**`.
- Neuroscience flavour is welcome (world names, ranks, badge titles), but every badge description says plainly what you did ("Make a cell fire faster than 400 times per second").
- No symbol glyphs in Rust string literals (ui-polish §8.1 forbidden list). Stars, locks, crowns, flames and trophies are painted (§14.9).

### 1.3 Copyright
Same rules as tutorial §1.2. Mini-game texts are original paraphrases. `sequence` puzzles describe the *steps* of a book listing in plain words; they never reproduce the code. `spot_the_slip` items quote at most 25 words of the book with the page, under the same "≤ 2 quotes per lesson" budget, counted per level.

### 1.4 Builds and verification
Per `~/.claude/rules/rust-builds.md`: `dn1-build check` after edits; targeted `cargo nextest run -p bionet-app game::` and `-p bionet-game-check` over ssh; clippy and the full suite once at the end of a lane. Headless screenshots as in learn §17 / ui-polish §19.

---

## 2. Game concepts (glossary for executors)

| Term | Meaning |
|---|---|
| **Campaign** | All worlds, nodes and the Summit, from `game/campaign.json`. |
| **World** | One book part: W0 Preface, W1–W7 chapters 1–7. |
| **Node** | A spot on a world's path: `level` (tutorial lesson), `boss`, `lab` (optional lesson), `minigame`. |
| **Level** | A node that is a lesson (tutorial, boss or lab). Has stars 0–3. |
| **Attempt** | One play of a level from start to completion (or until left). |
| **Stars** | Finished, Scientist, Master (§4). Best attempt is kept. |
| **XP** | Experience points, derived (§5). |
| **Rank** | Title from XP (§5.2). |
| **Badge** | Achievement for a milestone or discovery (§6). Hidden badges show "???" and a riddle until earned. |
| **Medal** | Bronze/silver/gold for a Time Trial or a bonus objective. Counts toward XP and badges, never stars. |
| **Codex** | Your collections: glossary words, figures reproduced, equations explained, tables opened, errata found, further-reading cards. |
| **Review deck** | Spaced-repetition items (Leitner boxes 1, 3, 7, 14, 30 days). |
| **Daily practice** | Up to 5 due review items plus one "Daily experiment" (a challenge step you already solved, replayed). |
| **Streak** | Days in a row with real learning; freezes forgive missed days. |
| **Sandbox** | Free play in the normal editor. Detectors award discovery badges. |
| **Profile** | A local player: nickname, avatar, class code, all progress. |
| **Teacher view** | PIN-guarded screen: class table, exports, imports, class settings. |
| **Reference** | The book companion reader of L-tutorial-ui, opened at the level's pages. |

---

## 3. The world map

### 3.1 Worlds

World colour = a ui-polish token name (text contrast already tested there, §4.7). Icons are game-painted (§14.9).

| World | Book part (pp.) | Name | Tagline (learner text) | Colour token | Icon | Levels | Labs | Boss |
|---|---|---|---|---|---|---|---|---|
| W0 | Preface (7–8) | Welcome Lab | Find your bench and press Run. | `accent` | Flask | 1 (t00_01) | `bionet.lesson.00_basics` | none (Graduation badge instead) |
| W1 | Ch. 1 (11–40) | Cortex City | A city of slow, noisy cells that think together. | `kind_neuron` | Brain | 7 (t01_01…t01_07) | 04_balance, 06_wta, stub lab S1, minigames | B1 Calm the Cortex |
| W2 | Ch. 2 (41–74) | Spike Springs | Charge a membrane until it fires. | `info` | Bolt | 13 (t02_01…t02_13) | 01_lif, 03_noise, 10_book_ch2, 17_book_noise, minigames | B2 Spike Sculptor |
| W3 | Ch. 3 (75–117) | Synapse Straits | Messages cross the gap, and gaps can learn. | `kind_synapse` | Synapse | 17 (t03_01…t03_17) | 02_synapses, 05_stdp, 11_book_ch3_synapses, stub lab S2, minigames | B3 The Learning Synapse |
| W4 | Ch. 4 (119–143) | Ion Channel Canyon | Open the gates and watch the spike rise. | `kind_input` | Gate | 8 (t04_01…t04_08) | 12_book_ch4_hh, minigames | B4 Squid Axon Showdown |
| W5 | Ch. 5 (145–202) | Cable Coast | Voltage spreads, fades and travels. | `tab_docs` | Wave | 13 (t05_01…t05_13) | 14 cable lab (planned), stub lab S3, minigames | B5 Cable Crossing |
| W6 | Ch. 6 (203–251) | Dendrite Forest | Build a whole neuron from little pieces. | `success` | Tree | 10 (t06_01…t06_10) | 15 cable lab (planned), stub labs S4, S5, minigames | B6 Build-a-Neuron |
| W7 | Ch. 7 (253–280) | Phase-Plane Peaks | See every spike as a path in a plane. | `warning` | Spiral | 9 (t07_01…t07_09) | 13_book_ch7_dynamics, minigames | B7 Hopf Hunter |
| Summit | whole book (pp. 69, 141, 186–187, 237) | The Summit | Pick the simplest model that answers the question. | `accent` | Crown | — | — | Finale: The Model Chooser |

Stub labs S1–S7 and mini-games are listed in §8. Levels are in the tutorial's lesson order (tutorial §2.4); the order *is* the path.

### 3.2 Map graph (suggested order)
```
W0 → W1 → W2 → W3 → W4 ─┬→ W5 → W6 ─┐
                        └→ W7 ───────┴→ Summit
```
- Same spine as tutorial §2.3. W7 needs t02_10 and t04_05 only, so after W4 the map shows a fork: "Cable Coast" (book order) or "Phase-Plane Peaks" (neurons first).
- The Summit is suggested after all seven bosses; it can be played any time (soft lock).

### 3.3 Node states (computed, never stored)

| State | When | Look | Click |
|---|---|---|---|
| `done` | best stars ≥ 1 | filled medallion (world colour tint), 3 painted stars under it (earned stars in `warning`, others ring `text_faint`) | opens level card |
| `up_next` | first node in path order that is `suggested` and not done; one per world | ring in world colour + chip `UP NEXT`; a 2-second pulse when the map opens (none with reduce motion) | opens level card |
| `suggested` | every listed prerequisite is done | ring in world colour, number inside | opens level card |
| `later` | some prerequisite not done | ring `input_border`, painted *open* padlock, title `text_muted` | level card with "We suggest finishing *X* first." and buttons `Play anyway` (Secondary) and `Go to X` (Primary) |
| `coming_soon` | lesson not embedded, or a `requires` component missing for every step (tutorial §10.8) | ring `text_faint`, painted closed padlock, chip `Coming soon` | card explains: "This level arrives in a later update." No play button. |
| `needs_julia` | `engine: julia` and the practice engine is running | ring `text_faint`, chip `Needs the full engine` | card: "BioNet could not start Julia. You can read this level in the Reference." Button `Open Reference`. |

Prerequisites: a level's `prerequisites` from its lesson file (tutorial §10.3), else the previous level node of the same world; a world's first level requires the previous world's boss *or* last level (whichever comes first in the path). Bosses require every level of their world (suggested only). Labs and mini-games have no prerequisites unless the world file lists them.

### 3.4 Level path layout
- Per world, nodes are laid out as a snake (PiSim `quest.rs`): 5 nodes per row, odd rows reversed, cell 120 × 116 px; boss medallion radius 30, level 24, lab and mini-game 18 (diamond shape for labs, rounded square for mini-games, so shape tells the kind, not colour).
- Connectors: 3 px `line`; 4 px world colour behind done nodes.
- Optional nodes (labs, mini-games) hang off the main path on a short dashed branch next to the level they belong to (`attach_to` in the world file, §13.3).
- Under each node: up to 17 characters of the title (ellipsis), 12 px `text_muted`.

---

## 4. Stars, hints and "predict then run"

### 4.1 What is recorded per attempt (`LevelAttempt`, built from the runner, §14.4)

| Field | Source |
|---|---|
| `completed` | learn §12.5: every *available* step done (steps hidden by `requires` do not count, T-D5) |
| `preds_total`, `preds_right` | prediction steps available in this attempt; right = the runner's verdict for the locked answer (§4.3) |
| `challenges_total`, `challenges_unaided` | challenge steps; unaided = passed with `answer_shown == false` |
| `manip_answer_shown` | manipulation steps where "Show me the answer" was used |
| `hints_used` | sum of `hints_shown` over all steps |
| `runs` | per step: number of finished non-demo experiment runs (sweeps count as one) |
| `quiz_first_try` | per quick-check question: was the first click right (may be filled after completion) |
| `bonus` | which bonus objectives of the level (§13.3 `bonus`) were met |
| `seconds` | wall time from level start to completion (shown on the card; never scored except Time Trials) |

### 4.2 Star rules (exact; `game::score::stars(attempt, meta) -> Stars`)
```
finished  = completed
pred_ratio = if preds_total > 0 { preds_right / preds_total } else { 1.0 }
scientist = finished && pred_ratio >= meta.scientist_ratio          // default 0.6
master    = scientist
            && challenges_unaided == challenges_total
            && manip_answer_shown == 0
            && hints_used <= meta.hint_allowance                    // default 1
            && meta.master_extra.iter().all(|c| c.holds(attempt))  // optional, §13.3
stars = finished as u8 + scientist as u8 + master as u8              // 0..=3
```
- `master_extra` kinds (all optional, per level, in the world file): `max_runs {step, n}` (that step passed within n runs), `max_total_runs {n}`, `bonus {id}` (a bonus objective met). Bosses use them (§7).
- The quick check gives XP and review items, not stars (it happens after completion, so a star could not depend on it without delaying the result).
- Best result per level: `best_stars = max` over attempts; the attempt with the best stars (ties: fewer hints, then fewer runs) is stored as `best`.
- Level card and HUD show the criteria plainly: `Finished`, `Scientist: get 3 of 5 predictions right`, `Master: solve the challenges yourself, at most 1 hint`. While playing, the lesson tab strip (§14.6) shows which ones this attempt can still earn ("This try can still earn 3 stars").

### 4.3 Predict then run
- Prediction steps are graded by the existing runner: choice answers by index, numeric answers within the step's tolerance (bionet-lesson). The runner exposes the verdict (`lesson::run::prediction_verdict`, §14.4).
- **Closeness feedback** for numeric predictions (game layer only, after the run): `Bullseye` (|guess − answer| ≤ tol), `Close` (≤ 3·tol), `Far` (otherwise). Shown as a chip next to learn's "You got it!" / "Not quite" callout, with the measured value. Only Bullseye counts as right.
- XP: 10 per prediction that was right the *first time it was ever locked* by this profile (§5). Replays do not add prediction XP (the answer is known by then), but they still count for the replay's Scientist star (mastery by replay is allowed and encouraged).
- A wrong prediction adds that lesson's **misconception card** to the review deck (§10.2).

### 4.4 Hints and "Show me"
- First hint per level is free for the Master star (`hint_allowance` 1; world files may set 0–3 per level; bosses 2).
- Hint button label in the goal HUD (learn §12.7, game suffix): `Need a hint?` and below it, muted 12: `Master star: {used}/{allowance} hints used`. After the allowance: `More hints are fine. This try can still earn 2 stars.`
- "Show me the answer" keeps learn's text; game suffix line: `Using the answer is fine. You still finish the level.`

### 4.5 Time Trials and bonus objectives (medals)
- **Time Trial** (opt-in, per profile setting `timed_modes`, default off; teacher can disable for a class): available on any level with a challenge step after the level is finished. Starting it replays only the challenge steps in order with a visible timer (wall clock from step entry to pass). Medal thresholds per challenge in the world file (`time_trial {step, gold_s, silver_s, bronze_s}`); defaults when missing: gold = 1.5 × the reference playthrough time measured by L-game-qa with the solution typed by hand (recorded in the world file), silver 3×, bronze 6×. Hints or "Show me" end the trial without a medal (said up front).
- **Bonus objectives** (`bonus` list, any level): constraint goals checked on an attempt: `max_runs`, `max_total_runs`, `no_hints`, `tight {step, condition_index, tol_factor}` (pass a condition with the tolerance scaled by `tol_factor` < 1, evaluated on the stored report's measured value), `predict_all` (every prediction right). Each met objective = a medal (tier given in the file). Bosses list theirs in §7.
- Medals add XP (bronze 5, silver 10, gold 20, best per objective) and count toward medal badges (§6).

---

## 5. XP and ranks

### 5.1 XP (derived; `game::score::xp(profile, campaign) -> u32`)
| Source | XP | Counted |
|---|---|---|
| Stars | 20 per best star | per level (tutorial, boss, lab) |
| Predictions | 10 | per prediction step right on its first-ever lock |
| Quick check | 10 | per question right on its first-ever click |
| Boss bonus | 50 | per boss completed (any stars) |
| Mini-games | 10 per item solved first try, 5 if solved later | per item, once |
| Daily review | 5 per right answer | at most 10 answers per day count |
| Daily experiment | 15 | per day it is solved |
| Medals | 5 / 10 / 20 | best medal per objective or trial |
| Codex | 5 per figure reproduced with a passing fit; 2 per equation explained; 1 per glossary word | once each |
| Badges | as listed in §6 (25, 50 or 100) | once each |

`xp_log: {day: xp}` stores the *increase* of `xp()` measured after each event (the app computes `xp()` before and after `ingest`); it feeds "This week" on the class board and is never summed for the total.

Maximum campaign XP (all content shipped; checker recomputes it, §16.1): ≈ 98 levels × 60 + 101 predictions × 10 + ≈ 190 quiz × 10 + 8 × 50 + mini-games 50 × 10 + badges ≈ 3 500 + codex ≈ 1 500 → about 14 000, plus reviews. Top rank is set at 8 000 so that perfection is never needed (`bionet-game-check::rank_reachable`: top threshold ≤ 70 % of max campaign XP without reviews).

### 5.2 Ranks (`game/ranks.json`)
| # | Title | XP | Rank-up banner text |
|---|---|---|---|
| 0 | Ion Channel Apprentice | 0 | — |
| 1 | Membrane Tinkerer | 150 | You can charge a membrane in your sleep. |
| 2 | Spike Starter | 400 | Your cells fire when you want them to. |
| 3 | Synapse Wrangler | 800 | You make messages cross the gap. |
| 4 | Plasticity Gardener | 1 400 | Your synapses grow and shrink as they learn. |
| 5 | Gate Keeper | 2 200 | Sodium and potassium answer to you. |
| 6 | Phase-Plane Navigator | 3 200 | You read a spike as a path in a plane. |
| 7 | Compartment Architect | 4 500 | You build neurons piece by piece. |
| 8 | Hines Engineer | 6 000 | You solve a whole tree in one sweep. |
| 9 | Cable Master | 8 000 | The whole book is your lab. |

Ranks are titles only; they unlock nothing (G-D3). The profile screen shows the next rank and "{n} XP to go".

---

## 6. Badges

Each badge: `id`, `title`, `desc` (what you did, plain), `category`, `xp` (25 / 50 / 100), `hidden` (sandbox riddles), `trigger` (§13.5). Evaluated by `game::badges::newly_earned(profile, campaign, ctx)` after every event (pure; PiSim `newly_earned`). World- and boss-specific badges are generated from the campaign file. Painted badge shapes by category (§14.9): campaign = shield, practice = flame, codex = book, discovery = hexagon.

### 6.1 Campaign and book milestones (32)
| id | Title | Description | XP | Trigger |
|---|---|---|---|---|
| first_level | First Spike | Finish your first level. | 25 | levels_done ≥ 1 |
| graduation | Lab Graduate | Finish the Welcome Lab. | 25 | world_done W0 |
| world:w1 … world:w7 | Cortex City Cleared, Spike Springs Cleared, Synapse Straits Cleared, Ion Channel Canyon Cleared, Cable Coast Cleared, Dendrite Forest Cleared, Phase-Plane Peaks Cleared | Finish every level in {world}. | 50 each (7) | world_done (tutorial levels + boss; labs and mini-games not needed) |
| boss:b1 … boss:b7, boss:finale | Cortex Calmer, Spike Sculptor, Synapse Teacher, Squid Tamer, Cable Crosser, Neuron Builder, Hopf Hunter, Model Chooser | Beat the boss of {world}. | 50 each (8) | level_done boss id |
| boss_1 | Boss Beater | Beat your first boss. | 25 | bosses_done ≥ 1 |
| stars_25, stars_100, stars_200 | Twenty-Five Stars, A Hundred Stars, Star Collector | Collect 25 / 100 / 200 stars. | 25, 50, 100 | total_stars |
| shiny_5, shiny_25 | Shiny, Gold Standard | Get 3 stars on 5 / 25 levels. | 50, 100 | three_star_levels |
| self_starter | Self-Starter | Finish 5 levels with no hints and no answers shown. | 50 | clean_levels ≥ 5 |
| sharp_eye_10, sharp_eye_50 | Sharp Eye, Oracle | Get 10 / 50 predictions right the first time. | 25, 50 | first_preds_right |
| quiz_10, quiz_50 | Quiz Whiz, Know-It-All | Answer 10 / 50 quick-check questions right the first time. | 25, 50 | first_quiz_right |
| book_25, book_50, book_100 | Quarter Book, Half Book, Whole Book | Finish the levels for 25 % / 50 % / 100 % of the book's sections. | 25, 50, 100 | coverage_fraction (from `tutorial/coverage.json`: a section counts when all its lessons are done) |
| skip_ahead | Neurons First | Enter Phase-Plane Peaks before Cable Coast. | 25 | first level of W7 started while W5 has no done level |

### 6.2 Practice (9)
| id | Title | Description | XP | Trigger |
|---|---|---|---|---|
| memory_10, memory_50 | Good Memory, Elephant Memory | Get 10 / 50 daily-review answers right. | 25, 50 | review_right |
| myth_buster | Myth Buster | Clear 10 misconception cards from your deck (reach box 3). | 50 | misconception cards with box ≥ 3 |
| streak_3, streak_7, streak_30 | On a Roll, Week of Spikes, Brain Month | Learn 3 / 7 / 30 days in a row. | 25, 50, 100 | best_streak |
| daily_10 | Lab Regular | Solve 10 daily experiments. | 50 | daily_done |
| medal_10 | Medal Case | Win 10 medals. | 25 | medals ≥ 10 |
| gold_5 | Golden Hands | Win 5 gold medals. | 50 | gold medals ≥ 5 |

### 6.3 Codex (12)
| id | Title | Description | XP | Trigger |
|---|---|---|---|---|
| words_25, words_150 | Word Collector, Walking Glossary | Open 25 / 150 glossary words. | 25, 50 | codex.glossary |
| figure_1, figure_20, figure_all | Figure Maker, Figure Hunter, Every Figure | Reproduce 1 / 20 / every simulated book figure with a passing fit. | 25, 50, 100 | codex.figures with fit passed (63 "S" figures, tutorial §8.4) |
| equation_25, equation_100 | Equation Explorer, Equation Whisperer | Open "Explain" on 25 / 100 equations. | 25, 50 | codex.equations |
| tables_all | Table Turner | Open all 10 book tables in the Reference. | 25 | codex.tables = 10 |
| bug_5, bug_all | Bug Hunter, Proofreader | Spot 5 / all 16 slips in the book. | 25, 100 | codex.errata (§8.4) |
| reading_7 | Librarian | Collect the further-reading card of every chapter. | 25 | codex.reading = 7 (§8.5) |
| listings_10 | Code Reader | Solve 10 listing puzzles. | 50 | minigames of kind sequence solved |

### 6.4 Sandbox discoveries (19; detectors in §11)
Hidden badges (12) show `???` with the riddle until earned. Visible ones (7) show title and description from the start.

| id | Title | Hidden | Riddle (shown while hidden) | Description (after) | XP |
|---|---|---|---|---|---|
| first_run | Bench Warmer | no | — | Run your own network in the sandbox. | 25 |
| first_spike_sandbox | Spark | no | — | See a spike in a network you built. | 25 |
| first_action_potential | All or None | no | — | Make a Hodgkin-Huxley cell fire a full action potential. | 25 |
| builder | Architect | no | — | Build and run a network with 3 populations and 2 connections. | 25 |
| figure_match | Copycat | no | — | Match a book figure in figure mode. | 25 |
| saver | Keeper | no | — | Save a network you made. | 25 |
| explorer | Explorer | no | — | Open 10 different examples. | 25 |
| refractory_ceiling | Speed Limit | yes | How fast can one cell possibly fire? | Make a cell fire faster than 400 times per second. | 50 |
| synfire_chain | Domino Effect | yes | Some chains pass a wave of spikes along. | Build a chain of 4 groups that fire one after another. | 100 |
| ei_balance | Calm Crowd | yes | A crowd stays calm when someone says "shh". | Keep an excitatory crowd firing gently with inhibition. | 50 |
| burster | Chatterbox | yes | Some cells talk in short bursts. | Make an Izhikevich cell fire in bursts. | 50 |
| limit_cycle | Round and Round | yes | Some loops come back to the same size. | Find a limit cycle in a 2-D system. | 50 |
| hopf_found | Hopf Hunter | yes | Turn one knob slowly: rest, then rhythm. | Find where rest turns into rhythm (a Hopf bifurcation). | 100 |
| butterfly | Butterfly | yes | Two almost equal starts. Two different futures. | Watch two nearly equal starts of the Lorenz system split apart. | 50 |
| kaboom | Kaboom | yes | What happens if the time step is too big? | Make a simulation blow up, and learn why. | 25 |
| stable_cn | Steady Hands | yes | One method stays calm with big steps. | Run a cable with Crank-Nicolson at a big time step, stable. | 100 |
| collision | Head-On | yes | What if two spikes meet in the middle? | Make two action potentials collide on a cable. | 100 |
| saltatory | Leapfrog | yes | Some axons wear a coat. | Run a myelinated axon and see the spike hop. | 50 |
| big_network | Crowd Control | yes | How big a brain can you run? | Simulate 10 000 neurons for one second. | 50 |

---

## 7. Boss levels

Every boss is a lesson file `game/bosses/<id>/lesson.json` (schema 1 + l-lessonfmt extensions, G-D2), id `bionet.game.boss.<id>`, with `book` refs, a misconception, recap and a 3-question quiz. A boss teaches nothing new: it combines the chapter. Structure of every boss: **Briefing** (narrative, the mission in 2–3 sentences) → **Predict** (1–2 predictions that use the chapter's formulas) → **Missions** (2–3 challenge steps with conditions; changeable knobs only) → **Proof** (checkpoint) → **Debrief** (reflection). Steps that need a missing lane carry `requires` and are hidden (T-D5); the boss is still finishable with the rest. Numbers marked (pin) are measured by L-game-content on the boss's engine with the reference solution, banded as in tutorial §1.5. `hint_allowance` 2 for bosses.

| Boss | World | Engine / tier | Base network | Missions (conditions) | Master extra and bonus medals |
|---|---|---|---|---|---|
| **B1 Calm the Cortex** `b1_calm_cortex` | W1 | any (R0) | `examples/inhibition_stabilized/network.json` (bionet.lif, poisson, exp_cond; pops as in that file) | Predict: (a) "Can one cell both excite and inhibit?" choice → no (Dale, pp. 14–17, 76); (b) "What share of cortical cells are inhibitory?" choice 15–20 % (pp. 31–33). M1: with inhibition switched off (proj_setup weight 0 on the I→E projection) the E rate runs high; set the inhibitory weight (proj_changeable, range from the example ×0..×3) so that the E mean rate lands in [5, 15] Hz over [500, 2000) ms (pin). M2: keep it there and raise the drive rate by 25 % (setup); E rate must stay ≤ 20 Hz (pin) — the inhibition-stabilized effect (p. 33). M3 (`requires: instrument:rate`): read the population rate in 10 ms bins and predict whether one cell's spike count in 10 ms tells the drive level (no; population yes, pp. 17–18, 38). Proof: checkpoint E isi_cv ≥ 0.5 (irregular, pin). | master_extra `max_runs {M1, 4}`. Bonus: `tight {M1, 0, 0.5}` silver; `predict_all` bronze. |
| **B2 Spike Sculptor** `b2_spike_sculptor` | W2 | M1, M3 any (R0); M2 julia (`requires: book.izhikevich2007, stim_step`) | N-LIF (tutorial §1.6) + N-POIS; M2 uses N-IZH07 | Predict: rheobase of the default LIF = 187.5 pA (V_th/R, p. 58); ISI at 300 pA from T = τ ln(RI/(RI − V_th)) + t_ref (pin). M1: set `cell_a.i_e` so that cell_a fires at 40 ± 2 Hz over [200, 2000) (exact value from the closed form; learn lesson 1 uses 303.5 pA as reference). M2: pick the largest `dt` (step dt control 0.01–1 ms) for which the first 4 RS spike times stay within 1.5 ms of the fine-step times of Table 2.2 (p. 70; book-gap B: dt 1 is within ±1.5 ms). M3: make a Poisson drive whose ISI CV is in [0.85, 1.15] and a regular one (bionet.regular_input if available, else LIF) with CV ≤ 0.1 (pp. 70–73). Proof: checkpoint both. | master_extra `max_runs {M1, 2}` ("use the formula"). Bonus: `no_hints` silver. |
| **B3 The Learning Synapse** `b3_learning_synapse` | W3 | julia; M2–M3 `requires: L-plasticity weight probes (proj_probes w)` | Song et al. lite: `bionet.lif` post + 2 groups of `bionet.poisson` inputs (correlated group via L-stoch `poisson_corr` when present) onto `bionet.exp_cond_stdp` (pp. 106–107) | Predict: with unrelated pre and post spikes, does the default window push weights up or down? (down, because the LTD side is larger: A_ltd·τ_ltd > A_ltp·τ_ltp, pp. 101–102). M1 (R0-capable fallback, always visible): keep the post rate in [5, 20] Hz with 3 synapse types (exc, inh, shunting) by tuning the inhibitory weight (pp. 90–92). M2: tune the LTD/LTP ratio so that after 100 s (pin; reduce if too slow, tutorial risk 4) the correlated group's mean weight is ≥ 2× the other group's (`weight_ratio`). M3: show the weights end near the bounds (`weight_frac_near_bounds` ≥ 0.7, pin) — bimodal (p. 107). Proof: checkpoint post rate still in band. | master_extra `max_total_runs {8}`. Bonus: `tight {M1, 0, 0.5}` bronze. |
| **B4 Squid Axon Showdown** `b4_squid_axon` | W4 | julia (R0j: `bionet.hh`) | N-HH (100 pF patch; 1 µA/cm² = 100 pA) | Predict: E_K from the Nernst equation with Table 4.1 (−75.9 mV, p. 124). M1: find the rheobase: sweep `i_e` (sweep step, 200–260 pA, n 7); condition `crossing_x` at 230 ± 11.5 pA (book-gap B: 2.3 µA/cm²). M2: make the patch fire repetitively at 60 ± 5 Hz over [20, 100) ms (6.3 µA/cm² ≈ 60 Hz, p. 140; pin on bionet.hh). M3: predict and confirm the type II jump: below about 6.2 µA/cm² no sustained firing, then a sudden start at ≈ 52–60 Hz (pp. 140–141; lesson 12 title "never lower"). Proof: checkpoint spike peak > +20 mV. | master_extra `max_runs {M2, 4}`. Bonus: `tight {M1, 0, 0.5}` gold. |
| **B5 Cable Crossing** `b5_cable_crossing` | W5 | julia, `requires: bionet.cable` (L-cable) | N-CABLE: 4 mm HH axon, sealed ends (pp. 184–186) | Predict: steady voltage at 1 λ from a point input = e⁻¹ ≈ 37 % (p. 154). M1: choose the solver (θ control: 0 FE, 0.5 CN, 1 BE) and dt so that the run is stable with dt ≥ 10× the FE limit (FE 0.0062 ms vs CN 0.31 ms, p. 177): condition no non-finite state and CN chosen. M2: stimulate both ends; both APs must meet and vanish (`spike_count` at the two ends = 1 each, centre compartment 1 spike, pin). M3: speed between 1 mm and 3 mm in [0.4, 0.5] mm/ms (`velocity`, tutorial §12.1 erratum p. 185). Proof: checkpoint shape constant (amplitude at 1 mm vs 3 mm within 2 mV). | master_extra `max_total_runs {6}`. Bonus: `predict_all` silver. |
| **B6 Build-a-Neuron** `b6_build_neuron` | W6 | julia, `requires: bionet.cable` with segment table | myelinated axon of t06_06 (Tables 6.1–6.2, pp. 220–225) + branched dendrite of t06_08 (pp. 231–233) | Predict: does one long 0.2 mm compartment make the spike faster, slower or wrong? (wrong shape and timing, p. 219). M1: pick compartment length (d-λ rule, p. 207–208) so the spike peak is within 2 mV of the fine reference and the run uses ≤ 2× the compartments of the rule (pin). M2: tune node spacing so conduction is ≥ 3× faster than the unmyelinated control (pin). M3: choose where to inject on the branched dendrite (injection site control) so the soma response is largest; then show that inhibition placed near the soma vetoes it (`requires` optional; book-gap item 3.3, pp. 77–78). Proof: checkpoint. | master_extra `max_total_runs {8}`. Bonus: `no_hints` gold. |
| **B7 Hopf Hunter** `b7_hopf_hunter` | W7 | julia, `requires: book.fhn` (L-ch7) + instrument `phase` | N-2D with `book.fhn` (pp. 273–277) | Predict: equilibrium type at I = 0 (stable spiral; τ −1.58, Δ 1.35 — tutorial erratum p. 275–276). M1: find the I where rest turns into rhythm: condition on a sweep of I (−0.5…−0.2, n 31): amplitude after the transient jumps above 1.0 between −0.36 and −0.33 (Hopf ≈ −0.3465, book-gap B). M2: predict, then measure, the limit-cycle period at I = −0.4 (11.23 ± 0.3). M3: slow ramp of I (protocol) — oscillations start *later* than the static Hopf point (p. 276–277, Fig 7.7a): condition `cross_time` of amplitude after the ramp passes −0.3465. Proof: checkpoint `classify` = "unstable spiral" at I = −0.4. | master_extra `max_runs {M1, 5}`. Bonus: `tight {M2, 0, 0.5}` gold. |
| **Finale: The Model Chooser** `finale_model_chooser` | Summit | julia (mixed; each case has its own `requires`) | four small networks, one per case | Four cases. Each = a choice prediction "Which is the simplest model that can answer this?" (options: integrate-and-fire, Izhikevich, Hodgkin-Huxley, cable, compartments, phase plane) + a short checkpoint run in that model. Grounded in the book's own comparisons: costs 5 / 13 / 1200 flops per ms (p. 69), the review of §4.6 (p. 141), the cable summary §5.6 (pp. 186–187), §6.10 (p. 237). Case 1 "How fast can a cell fire at most?" → IF with t_ref (rate ceiling, p. 17). Case 2 "A drug halves g_K: what happens to spike width?" → HH (checkpoint: half-width grows, pin). Case 3 "Does an input at a dendrite tip reach the soma, and how late?" → cable (checkpoint: attenuation and delay, pin). Case 4 "Why does this cell start firing at a nonzero rate?" → phase plane (Hopf; checkpoint classify). | master_extra `predict_all` is not used (choices are the point); Master = standard rule. Bonus: all four first-try right gold. |

Boss celebration title is `BOSS DEFEATED!` (learn's `LESSON COMPLETE!` text is kept for ordinary levels, so learn's scene still matches); the Finale shows `YOU REACHED THE SUMMIT!`.

---

## 8. Labs and mini-games (what the lessons only read)

### 8.1 Bonus labs (existing lesson files; optional nodes)
| Lesson id | World | Attached to |
|---|---|---|
| bionet.lesson.00_basics | W0 | t00_01 |
| bionet.lesson.04_balance | W1 | t01_05 |
| bionet.lesson.06_wta | W1 | t01_06 |
| bionet.lesson.01_lif | W2 | t02_05 |
| bionet.lesson.03_noise | W2 | t02_12 |
| bionet.lesson.10_book_ch2 | W2 | t02_11 |
| bionet.lesson.17_book_noise | W2 | t02_12 |
| bionet.lesson.02_synapses | W3 | t03_07 |
| bionet.lesson.05_stdp | W3 | t03_12 |
| bionet.lesson.11_book_ch3_synapses | W3 | t03_09 |
| bionet.lesson.12_book_ch4_hh | W4 | t04_07 |
| bionet.lesson.13_book_ch7_dynamics | W7 | t07_08 |
| 14 / 15 cable labs (planned by book-gap; ids added when they exist) | W5 / W6 | t05_12 / t06_06 |

Labs earn stars and XP like levels; they do not count for "world cleared".

### 8.2 Stub labs (book parts the tutorial covers by reading cards only, tutorial §8.2)
Each is a short lesson file `game/labs/<id>/lesson.json` (2–4 steps) or a mini-game. All are optional nodes.

| Lab | Book part (p.) | Playable form | Tier |
|---|---|---|---|
| **S1 Fast Synapses** `lab_fast_synapses` | §1.4.1 Synaptic transmission stub (p. 39) | Lesson: two `bionet.exp_cond` synapses with τ_syn 1 vs 20 ms onto one LIF; predict which one makes the cell care about *when* inputs arrive (short τ); checkpoint: the 1-ms synapse fires the cell only for near-coincident inputs (two senders 1 ms vs 15 ms apart, pin). The reader note "fast synapse changes may compute" stays. | R0 |
| **S2 Circuit Detective** `lab_circuit_detective` | §3.8.1 Revised equivalent circuit, unfinished (p. 115) | Lesson with the W-efficacy explorer (tutorial §9.5) + 3 predictions: which change raises efficacy E = N·s·K (eq 3.39, p. 114) most for a given cost: more release sites N, higher release probability s, or bigger quantum K. The BioNet sketch is labelled as BioNet's own. | widget only (no engine) |
| **S3 Shrink the Cable** `lab_shrink_cable` | §5.2.6 "Unfinished" (pp. 157–158) | W-cable-units explorer: rescale x by λ and t by τ; challenge: make three cables with different diameters fall on one curve (dimensionless form). Prediction: after rescaling, do thick and thin cables differ? (no). | widget; optional run step `requires: bionet.cable` |
| **S4 Myelin Wrap** `lab_myelin_wrap` | §6.5.2 Capacitance formula, unfinished (p. 225) | Explorer: number of myelin wraps n → membrane capacitance factor (series capacitors, about 1/(2n)); predict the factor for the book's "1/200" (n = 100). Optional run (`requires`): t06_06 axon with internode c_m ×{1, 1/20, 1/200} and conduction speed compared (pin). | widget + optional julia |
| **S5 Twin Derivations** `lab_twin_derivations` | §6.16 Alternative derivations (pp. 243–251) | `sequence` mini-game: put the steps of both derivations of the compartment equation in order (original plain-words steps), then a choice question: "Do the two give different simulations?" (no, identical equations). | mini-game |
| **S6 Cortex Explorer** `mg_cortex_explorer` | descriptive anatomy of §1.2–1.3 (Brodmann areas, layers, Cajal drawings; pp. 18–37) | `hotspot_hunt` on the original BioNet diagrams of t01_04/t01_05 (layers I–VI, feedforward vs feedback targets of Table 1.1, a column, a minicolumn, a topographic map): "Find layer IV", "Which layer sends feedback?" | mini-game |
| **S7 Relation to Other Books** — no lab | Preface "Relation to other books" (p. 8) | Front matter (opinion text). Justified exception: nothing to do. It is shown in the Reference of t00_01. | — |

### 8.3 Mini-game kinds (G-D10; implemented once in `game/minigame.rs`)
| Kind | Play | Scoring | Data (§13.6) |
|---|---|---|---|
| `sequence` | Drag 4–9 cards into order (keyboard: select card, Up/Down to move). `Check` marks each card right/wrong in place (icon + text, not colour alone). | solved first try: 10 XP; later: 5 XP. No limit on tries. | `cards` in correct order (shuffled by a day-independent seed per item), optional `explain` |
| `hotspot_hunt` | Shows a tutorial `diagram` widget SVG (from the lesson folder) and a prompt "Find …"; click a hotspot. | per prompt; same XP rule | `diagram` (tutorial widget spec path), `prompts: [{text, hotspot_id}]` |
| `spot_the_slip` | Shows a short claim from the book page (≤ 25 words quote or paraphrase) and asks what is wrong (choice or numeric). Answer reveals the correction box text from the tutorial reader. | same XP rule; adds to Codex errata | `page`, `claim`, `question` (choice/numeric), `correction`, `lesson` |
| `estimate` | A log-scale slider: "About how many …?" Score by ratio r = guess/answer: within ×1.5 Bullseye, within ×3 Close, else Far. | Bullseye = solved | `question`, `answer`, `unit`, `range [lo, hi]`, `explain`, `page` |

### 8.4 Mini-game inventory
**`sequence` — book listings (22, one per listing group; all original plain-words steps, never code):** Fig 2.10 exponential-Euler IF program (p. 62); Fig 2.13 chattering neuron (p. 68); eq 3.11 direct summation (p. 88); eqs 3.28–3.29 direct STDP and 3.30–3.37 trace STDP (pp. 102–106, 2 items); eq 3.23 semi-implicit update (p. 95); Figs 4.8–4.9 staggered HH update (pp. 138–139); Figs 4.11–4.12 MATLAB HH reference (pp. 142–143); Fig 5.7 forward-Euler pseudocode (p. 164); Fig 5.9 backward Euler (p. 167); Fig 5.11 Crank-Nicolson (p. 171); Figs 5.18–5.19 CN test problem in Python/MATLAB (pp. 188–190); Figs 5.20–5.21 full cable constant and time-varying input (pp. 190–192); Figs 5.22–5.24 AP propagation (pp. 192–195); Thomas algorithm §5.8.5 (pp. 195–200); Fig 6.19 passive compartments (p. 239); Fig 6.20 active compartments (p. 241); Figs 6.21–6.24 branching pseudocode (pp. 243–244); Hines elimination Table 6.3 (p. 235); Hines back-substitution Figs 6.16–6.18 (pp. 234–235); §6.16 twin derivations (S5, 2 items counted once here). Each attaches to the lesson named in tutorial §8.4 for that figure.
**`hotspot_hunt` (3):** S6 Cortex Explorer (layers and areas, Figs 1.5–1.10 redrawn); synapse parts (W-synapse-steps, Fig 3.1, t03_02); HH circuit parts (Fig 4.5 redrawn, t04_04).
**`spot_the_slip` (16):** one per row of tutorial §12.1 (pp. 51, 57, 64, 85, 95, 101, 123, 124, 157/177/189–195, 164, 185/194, 188, 210–244, 234, 275–276, 276; the draft note on p. 266 is excluded as it is not a slip of content). Each appears on the level card of its lesson after that level is done, and joins the review deck.
**`estimate` (9):** sequential stages in a reaction time when each stage needs ≥ 10 ms to read a rate (the 100-step constraint, pp. 17–18); maximum firing rate set by a 2 ms refractory period (≈ 500 Hz, p. 17); neurons in the human cortex and synapses per neuron (§1.4 size and number, pp. 37–38; values from the book's text, pinned by L-game-content with the page); flops per ms for IF, Izhikevich, HH (5, 13, 1200, p. 69; 3 items); τ of the cat motoneuron (3.6 ms with the corrected C, p. 51); length constant λ of the book's dendrite (1 mm, p. 154).

### 8.5 Further-reading cards (bibliographies)
The annotated bibliographies (§1.5, §2.6, §3.9, §4.6, §5.7, §6.11, §7.6) become one collectible card per chapter: author, year, title only (tutorial §1.2). A card is collected when the world's boss is done; Codex shows it with a `Reference` link. Badge `reading_7`. The full Bibliography and Index (pp. 281–292) are back matter: they seed the glossary (tutorial §8.2 item 9); opening glossary words fills the Codex (badges `words_*`).

---

## 9. Coverage: every book item is playable

### 9.1 Rule and how it is checked
- Every numbered section of the book maps to tutorial lessons (tutorial §8.1). Every lesson is a level. So every section is a level by construction; `bionet-game-check::every_lesson_is_a_node` asserts that every lesson id in `tutorial/tutorial.json` appears exactly once as a `level` node.
- The 9 reading-card parts of tutorial §8.2 get labs, mini-games or collections (§8.2, §8.5 above); only front matter and back matter remain as reading (title page, contents, copyright, Preface "Relation to other books", Bibliography, Index), and even those feed the Codex.
- Every Appendix A item of book-gap (125) maps to a playable node or badge in the table below. `game/coverage_game.json` holds this table; `bionet-game-check::appendix_a_complete` asserts 125 rows, each pointing at existing node or badge ids (missing lesson files are allowed with a warning until their wave, §17).
- Figures, tables, equations, listings and errata: §9.3.

### 9.2 Appendix A → nodes (L = level `t…`, B = boss, Lab = lab or stub lab, MG = mini-game, Bd = badge)
| Item | Node(s) | Item | Node(s) | Item | Node(s) |
|---|---|---|---|---|---|
| 1.1 | L t01_01; Bd first_action_potential | 2.1 | L t02_01 | 2.12 | L t02_08 |
| 1.2 | L t01_03; Bd refractory_ceiling; MG estimate rate ceiling | 2.2 | L t02_02 | 2.13 | L t02_09 |
| 1.3 | L t01_06; B1 M3; MG estimate 100-step | 2.3 | L t02_03; MG slip p. 51; MG estimate τ | 2.14 | L t02_10; Bd burster |
| 1.4 | L t01_06 (Fig 1.17), t02_07 | 2.4 | L t02_04 | 2.15 | L t02_11; MG seq Fig 2.13 |
| 1.5 (opt) | L t01_02, t01_07 (prediction + review card); sim step `requires` L-ch3plast | 2.5 | L t02_05; Lab 01_lif | 2.16 | L t02_11; B2 M2 |
| 1.6 | L t01_05; B1; Bd ei_balance; Lab 04_balance | 2.6 | L t02_06 | 2.17 (opt) | L t04_08; MG estimate flops ×3 |
| 1.7 (opt) | L t01_05 S6 (W-receptive-field) | 2.7 | L t02_07; B2 predict | 2.18 | L t02_12; Lab 03_noise |
| 1.8 (opt) | L t01_05 S7 (W-orientation); MG S6 Cortex Explorer | 2.8 | L t02_07 (f-I) | 2.19 | L t02_12 S6; Lab 17_book_noise |
| 1.9 (opt) | L t01_05 reader; Bd big_network | 2.9 | L t02_07 S6–S7 | 2.20 | L t02_12 S7 |
| 1.10 (opt) | L t01_07 (stepper outer_product_memory) | 2.10 | L t02_08; MG seq Fig 2.10 | 2.21 (opt) | L t02_13 |
| | | 2.11 | L t02_08 | 2.22 | L t02_12; B2 M3 |
| 3.1 | L t03_01 | 3.13 | L t03_07; B3 M1 | 3.25 | L t03_14; B3 M2 |
| 3.2 | L t03_01, t01_02; B1 predict | 3.14 | L t03_07 | 3.26 | L t03_14 S7 |
| 3.3 (opt) | B6 M3 (veto, `requires`) | 3.15 | L t03_08 | 3.27 | L t03_14 S6; B3 M2 |
| 3.4 | L t03_03 | 3.16 | L t03_09; MG seq eq 3.23 | 3.28 | L t03_14, t03_12 S7 |
| 3.5 | L t03_03 | 3.17 | L t03_09; MG slip p. 95 | 3.29 (opt) | L t03_15 |
| 3.6 | L t03_03 | 3.18 | L t03_10 | 3.30 (opt) | L t03_15 reader + B6 M3 note; Lab 15 cable (when planned lab exists) |
| 3.7 | L t03_03 | 3.19 | L t03_10 | 3.31 (opt) | L t03_11, t03_15; review card |
| 3.8 | L t03_04 | 3.20 (opt) | L t03_11 (W-stp) | 3.32 | L t03_16 |
| 3.9 | L t03_05 | 3.21 (opt) | L t03_11 | 3.33 | L t03_17; Lab S2 |
| 3.10 | L t03_05; MG seq eq 3.11 | 3.22 | L t03_12; MG slip p. 101 | 3.34 (opt) | L t03_16 noise step |
| 3.11 | L t03_06 | 3.23 | L t03_13; MG seq STDP ×2 | | |
| 3.12 | L t03_07 | 3.24 | L t03_12, t03_13; B3 M3 | | |
| 4.1 (opt) | L t04_02 | 4.6 | L t04_04 | 4.11 | L t04_07; B4 M2 |
| 4.2 | L t04_02; B4 predict; MG slips pp. 123, 124 | 4.7 | L t04_05 | 4.12 | L t04_07; B4 M3; Lab 12_book_ch4_hh |
| 4.3 | L t04_03 | 4.8 (opt) | L t04_05 (W-flow) | 4.13 | L t04_03 |
| 4.4 | L t04_03, t04_06; Bd first_action_potential | 4.9 | L t04_06; MG seq Figs 4.8–4.9 | 4.14 | L t04_03 |
| 4.5 | L t04_04; MG hotspot HH circuit | 4.10 | L t04_06; MG seq Figs 4.11–4.12 | | |
| 5.1 | L t05_02, t05_03 | 5.7 | L t05_06; Bd kaboom | 5.13 | L t05_11 |
| 5.2 | L t05_03; B5 predict | 5.8 | L t05_07; MG seq Fig 5.9 | 5.14 | L t05_12; MG seq Figs 5.22–5.24 |
| 5.3 | L t05_04 | 5.9 | L t05_08 | 5.15 | L t05_12; B5 M2–M3; Bd collision |
| 5.4 | L t05_04 | 5.10 | L t05_08; Bd stable_cn; MG seq Fig 5.11 | 5.16 | L t05_13; MG seq Thomas |
| 5.5 | L t05_05, t05_06; MG slip p. 164 | 5.11 | L t05_09 | 5.17 (opt) | Lab S3 Shrink the Cable |
| 5.6 | L t05_05; MG seq Fig 5.7 | 5.12 | L t05_10; B5 M1 | | |
| 6.1 | L t06_01 | 6.6 | L t06_05; B6 predict | 6.11 | L t06_09 |
| 6.2 | L t06_02; B6 M1 | 6.7 | L t06_06; B6 M2; Bd saltatory; Lab S4 | 6.12 | L t06_10; B6 |
| 6.3 | L t06_03 | 6.8 | L t06_07 | 6.13 (opt) | L t06_10 S5; Lab S5; MG seq Figs 6.19–6.24 |
| 6.4 | L t06_03; MG seq Fig 6.19 | 6.9 | L t06_08; B6 M3 | | |
| 6.5 | L t06_04; MG seq Fig 6.20 | 6.10 | L t06_09; MG seq Hines ×2 | | |
| 7.1 | L t07_01 | 7.6 | L t07_05 | 7.11 | L t07_08; B7 predict |
| 7.2 | L t07_02 | 7.7 | L t07_05; Bd butterfly | 7.12 | L t07_08; B7 M1, M3; Bd hopf_found |
| 7.3 | L t07_02 | 7.8 | L t07_06 | 7.13 (opt) | L t07_08 (W-trap) |
| 7.4 | L t07_03; Bd limit_cycle | 7.9 | L t07_07 | 7.14 | L t07_09 |
| 7.5 | L t07_04; Lab 13_book_ch7_dynamics | 7.10 | L t07_07 | 7.15 (opt) | L t07_06 (S1, S7) |

All 125 rows (103 core + 22 optional) map to at least one level. Optional items whose *simulation* needs an optional lane (1.5, 3.3, 3.30) are still playable as predictions and review items now, and as runs when the lane exists (`requires`).

### 9.3 Figures, tables, equations, listings, errata
| Book element | Count | How it is played | Collected in |
|---|---|---|---|
| Figures "S" | 63 | figure mode (tutorial §10.6) inside their level step; fit pass = figure collected (+5 XP) | Codex: Figure Album; badges figure_* |
| Figures "W" | 24 | the step's widget; using it to the step's answer = collected | Figure Album |
| Figures "D" | 27 | viewing the drawing card in the Reference (and hotspot hunts for 1.5–1.10, 3.1, 4.5) = collected | Figure Album |
| Tables | 10 | opened in the Reference or used in the step (tutorial §8.5) | Codex; badge tables_all |
| Equations | 426 (all ranges, tutorial §8.3) | "Explain" card (tutorial §10.5) = collected (+2 XP) | Codex; badges equation_* |
| Listings | 22 groups | `sequence` mini-games (§8.4) | badge listings_10 |
| Errata | 16 | `spot_the_slip` (§8.4) | Codex; badges bug_* |
| Bibliographies | 7 | further-reading cards (§8.5) | badge reading_7 |
| Index terms | ≈ 250 glossary entries | opening a glossary word | badges words_* |

---

## 10. Daily practice, review deck and streak

### 10.1 Leitner deck (`game::review`, pure; PiSim `progress.rs` adapted)
- Boxes 0–4; intervals `[1, 3, 7, 14, 30]` days. Right: `due = today + INTERVALS[box]`, `box = min(box + 1, 4)`. Wrong: `box = 0`, `due = today + 1` (never the same session).
- Day number = whole days since 1970-01-01 **in UTC** (`game::review::today_utc()` from `std::time::SystemTime`; no new dependency). A class in UTC+1 or UTC+2 sees the day roll over at 01:00 or 02:00, which is harmless. A clock moving backwards never inflates a streak (PiSim `touch` rule).

### 10.2 Item sources (an item enters the deck only after its level is finished)
| Item kind | id | Content | Enters |
|---|---|---|---|
| `quiz` | `quiz:<lesson id>:<index>` | the lesson's quick-check question (learn quiz format), options shuffled with a seed of (item id, day) | at level completion: box 1 (due +3) if its first click was right, else box 0 (due +1); unanswered: box 0 |
| `misconception` | `myth:<lesson id>` | "True or false: *{misconception.statement}*" → false; feedback = `correct_view` (learn's `Remember:`) | when any prediction of that lesson was wrong in an attempt; box 0, due +1 |
| `prediction` | `pred:<lesson id>:<step id>` | choice predictions: prompt + options; numeric predictions only when the world file gives `distractors` (3 values) for that step | when the prediction was wrong; box 0, due +1 |
| `slip` | `slip:<minigame id>` | the spot-the-slip question | when the mini-game is solved; box 1 |
| `estimate` | `est:<minigame id>` | the estimate question as 4 choices (answer, ×0.1, ×10, ×100, seeded order) | when solved; box 1 |
| `boss` / `lab` quiz | as `quiz` | their quiz | as `quiz` |

### 10.3 Daily practice session
- Button in the map header and on the welcome card: `Daily practice ({n})`, n = due items capped at 5 (setting 3–10). Disabled with `All caught up for today` when n = 0 and the daily experiment is done.
- Order: overdue first, then most often wrong, then a day-seeded hash (PiSim `due_reviews`).
- One question at a time in a modal (440 px card, ui-polish `overlay_frame`): `Question {i} of {n} · from "{level title}"`; options as Secondary full-width buttons; right → `callout(Pass, "Yes! {why}")`; wrong → `callout(Info, "Not quite. Think about it and try another answer.")` (first answer decides the box); `Reference, p. {page}` ghost link under the feedback.
- End card: `{right} of {n} right the first time`, `Questions you missed come back tomorrow. That is how memories are built.`, `+{xp} XP`, button `Done`.
- **Daily experiment:** after the questions, an optional card `Daily experiment: {challenge goal}` picks one challenge step from a finished level (oldest last-played first; seed = day). `Try it` opens that lesson at that step (learn `lesson_goto`, with steps before it marked done for this run only, using the runner's existing debug-free path `start_lesson` + `lesson_goto` after marking prior steps done through a new `LessonRun::fast_forward(i)` owned by L-game-app's scoped grant, §14.4). Passing it = daily experiment done (+15 XP); it does not change that level's stars.

### 10.4 Streak and freezes
- A day counts when, that day: a level is completed, or a review session with ≥ 3 answers ends, or the daily experiment is solved (PiSim `touch`).
- Freezes: one earned at every 7th streak day, at most 2 held; missed days are covered automatically if enough freezes exist.
- Messages (banner, §14.8): Started `Streak started! Come back tomorrow to keep it going.`; Grew `{n}-day streak. A little every day beats a lot once.`; Saved `Streak saved: {n} days. A freeze covered {k} missed day(s).`; Reset `Fresh start. A new streak begins today.` (never mentions the lost number); EarnedFreeze `You earned a freeze. It covers one missed day.`
- Teacher setting `show_streaks` (default on) hides streak chips and banners for a class.

---

## 11. Sandbox free play and discovery detectors

### 11.1 When detectors run
- Only when no lesson is active (lessons report through their own events), except `figure_match` (from figure mode) and `first_action_potential` / `kaboom` which also fire inside levels.
- Evaluated on **Pause**, on **run end** (transport stops or the run reaches its length), and every 2.0 s of wall time while running (`game::detect::due(now_s, last_s)`), on a `SandboxSnapshot` built by the app: model summary (pops: id, component id, size, params; projections: pre, post, synapse id, weight, inhibitory flag from `links::is_inhibitory`), `dt_ms`, `t_ms`, spikes of the last 2000 ms per pop (from `SimHistory`), probed traces of the last 2000 ms, `sandbox_authored` (§11.3), last engine error code. Budget: < 2 ms per evaluation on 10 000 neurons (spikes are counted in one pass; detectors that already fired are skipped).
- Every detector is a pure function `fn(&SandboxSnapshot, &DetectorMemory) -> bool` in `game/detect.rs`. `DetectorMemory` keeps small cross-run facts (e.g., the FHN runs seen this session for `hopf_found`, a sliding count for `big_network`).

### 11.2 Detector definitions (exact)
| Badge | Criterion |
|---|---|
| first_run | `sandbox_authored` and ≥ 100 ms simulated |
| first_spike_sandbox | `sandbox_authored` and ≥ 1 spike in any non-Input-kind pop |
| first_action_potential | a probed `v` trace of a pop whose component is HH-family (`bionet.hh`, any id with CompIcon Hh, or ids starting `book.hh`) rises from < −50 mV to > +20 mV within 3 ms (sandbox or lesson) |
| builder | `sandbox_authored`, ≥ 3 pops, ≥ 2 projections, ≥ 200 ms simulated |
| figure_match | tutorial event `FigureReproduced{passed: true}` |
| saver | event `NetworkSaved` with `sandbox_authored` |
| explorer | 10 distinct `ExampleOpened` ids (stored set) |
| refractory_ceiling | some pop of `bionet.lif`-family (or any neuron) with mean rate > 400 Hz over ≥ 200 ms of the window |
| synfire_chain | `sandbox_authored`; ≥ 4 neuron pops P1…Pk (k ≥ 4) of size ≥ 10 joined by excitatory projections Pi→Pi+1; in the window, each Pi has active fraction ≥ 0.5 and the first-spike times after one common volley strictly increase along the chain (volley = first spike of P1 after the previous detection window) |
| ei_balance | an excitatory pop E (size ≥ 50) receiving from an inhibitory pop I (size ≥ 10 and 10–35 % of E+I neurons) with E mean rate in [1, 30] Hz and E ISI CV ≥ 0.7 over ≥ 1000 ms |
| burster | a pop of an Izhikevich component (`bionet.izhikevich`, `book.izhikevich2007*`) with ≥ 3 groups of ≥ 2 spikes where intra-group ISIs < ¼ of inter-group ISIs (the CH pattern, pp. 65–68) |
| limit_cycle | a 2-D component pop (ids from L-ch7: `book.vanderpol`, `book.fhn`) with both states probed whose amplitude (max − min of x1) over the last third of ≥ 3 cycles varies by < 5 % and is > 0.5 |
| hopf_found | two runs this session of the same `book.fhn` pop: one with amplitude of x1 after the transient < 0.1 and one with > 1.5, whose input parameter (I, the parameter name L-ch7 uses) differs by ≤ 0.05 |
| butterfly | two `book.lorenz` pops (or two runs) with initial states differing by < 1e-3 whose x1 traces differ by > 5 at some time ≤ 40 time units |
| kaboom | engine error `nonfinite_state` (or the code L-cable/engine uses for divergence) on any run, sandbox or lesson; the banner adds "This is exactly what the book warns about on p. 165." |
| stable_cn | a `bionet.cable` pop with solver θ = 0.5 (parameter as named by L-cable; verify in the catalog), dt_ms ≥ 0.1, ≥ 20 ms simulated, every probed value finite |
| collision | a `bionet.cable` HH pop with ≥ 50 compartments probed where two spikes start at opposite ends and the middle compartment spikes exactly once, end compartments once each |
| saltatory | a `bionet.cable` pop whose segment table has ≥ 3 node segments with g_Na ≥ 5× the internode value, and a spike reaches the last compartment |
| big_network | total neurons ≥ 10 000 and ≥ 1000 ms simulated in one run |

### 11.3 `sandbox_authored`
True after at least one structural edit (add population, connect, delete) since the network was created empty or opened from an example/file; reset when another example or file is opened. Opening the `synfire_chain` example and pressing Run therefore does not award "Domino Effect"; changing it (or building one) does. Sandbox badges are announced with a banner and a short "What you found" card with a `Reference, p. X` link and, where one exists, a `Try the level` button.

### 11.4 Discovery journal
The Badge cabinet tab "Discoveries" lists the 19 sandbox badges; hidden ones show a painted hexagon with "?" drawn as a shape (not a glyph), the riddle, and the world it belongs to.

---

## 12. Profiles, class board and teacher view

### 12.1 Profiles
- First start with the game layer on: a welcome card `Who is playing?` with `Nickname` (TextEdit, max 24 chars, default `Player 1`), 8 avatar colours (Okabe-Ito population palette, ui-polish §4.5) × 6 painted avatar shapes (neuron, synapse, axon, spike, star, wave), optional `Class code` (max 12 chars, letters/digits/-). `Start` creates the profile. A `Skip` keeps a default profile named `Me`.
- Existing learn/tutorial progress (`config/progress.json`) is copied into the first profile's folder (migration v0 → v1, §13.8); the old file is left in place, untouched.
- Profile chip in the map header and the top bar (avatar 20 px + nickname + rank title); click → menu: switch profile, new profile, edit, remove (confirm `Remove {name} and all their progress from this computer?` Danger `Remove`).
- `--profile <id>` CLI flag selects a profile (classroom shortcuts).

### 12.2 Profile screen (rank and skills)
Avatar 56 px, nickname, rank title (`accent`), XP and a rank bar to the next rank (`{n} XP to {next}`); totals row: stars, levels done, bosses, badges `{n}/72`, best streak; **skills**: one row per world with a 0–100 % mastery meter = stars earned / max stars of its tutorial levels and boss, and the 3 most recent "You learned about …" chips from lesson recaps; buttons `Badges`, `Codex`, `Export my progress`.

### 12.3 Class board (local, opt-in; off by default)
- Teacher setting `board_enabled` (default false). Student setting `show_on_board` (default false; the toggle reads `Show my nickname on the class board`).
- Entries: local profiles with the same class code and `show_on_board`, plus imported exports (§12.5) with that class code and `show_on_board` true in the export.
- Tabs: `This week` (sum of `xp_log` over the last 7 days), `Stars`, `Most improved` (this week minus last week, only positive values shown). Top 10, then a separator and `You` if not in the top 10. No ranks below 10 are shown for others ("and 12 more learners").
- Text under the board: `Everyone learns at their own speed. The board is just for fun.`

### 12.4 Teacher view
- Opened from the map header `Teacher` ghost button. First use: set a 4–8 digit PIN; stored as FNV-1a-64 of (PIN + a random per-machine salt) in `profiles.json`. The screen says: `This PIN keeps students out of teacher settings by accident. It is not strong security.`
- Tabs:
  1. **Class**: table, one row per profile (local + imported) with the class code filter: nickname, levels done / 78, stars, bosses, XP, rank, last active date, review accuracy (right / answered, last 30 days), open misconceptions (count of `myth:` cards in box 0–1), hints per level (mean). Click a row → per-world grid (stars per level, colour + number, plus a `?` mark for levels with open misconceptions).
  2. **Misconceptions**: per lesson, how many students have its misconception card in box 0–1, with the `statement` and `correct_view` texts (teacher-facing, from the lesson's `Misconception` block) and a `Reference, pp.` link: a ready-made "what to revisit in class" list.
  3. **Export / import**: `Export class CSV`, `Export class JSON`, `Import student files…` (in-app file window from learn §10.5, multi-select of `*.bionet-progress.json`), `Remove imported`.
  4. **Class settings**: `Game features` (on / off / student's choice), `Class board` (on/off), `Streaks` (on/off), `Time Trials` (on/off), `Highlight world` (none or W0–W7: map shows a `Your class is here` flag), `Daily practice size` (3–10).
- Settings are stored in `profiles.json` `teacher.settings` and apply to every profile on this machine.

### 12.5 Export formats
- **Student export** (`Export my progress` on the profile screen): `<nickname>-<date>.bionet-progress.json` = `{"format": "bionet-progress-export", "version": 1, "exported_day": 20405, "profile": {id, nickname, class_code, avatar, show_on_board}, "game": <GameProfile without settings>, "progress": <learn/tutorial Progress without notes>, "notes": <only if the student ticked "Include my notes and reflections">}`. Reflections and notes are never exported without that tick.
- **Class CSV** (UTF-8, comma, header row, one row per profile × level that has an attempt): `class_code,profile_id,nickname,world,level_id,level_title,kind,best_stars,finished,scientist,master,attempts,hints_used_best,answers_shown_best,preds_right_first,preds_total,quiz_first_right,quiz_total,minutes_total,first_done_date,last_played_date` (dates ISO `YYYY-MM-DD`).
- **Class summary CSV** (one row per profile): `class_code,profile_id,nickname,xp,rank,levels_done,stars,bosses,badges,best_streak,review_right_30d,review_answered_30d,open_misconceptions,last_active_date`.
- **Class JSON**: `{"format": "bionet-class-export", "version": 1, "class_code", "exported_day", "students": [<student export without notes>]}`.
- Import merges by `profile.id`; a newer `exported_day` replaces an older import of the same id; imported profiles are read-only (shown with an "imported" chip).

---

## 13. Data formats

### 13.1 Choice: a separate `game/**` tree (G-D1)
Options considered: (a) game fields inside `tutorial/**` lesson and unit files; (b) optional fields in `tutorial.json`/`unit.json` only; (c) a separate tree keyed by lesson id. **Chosen: (c).** Reasons: `Lesson` rejects unknown fields and its core types are frozen (l-lessonfmt D-F1), so (a) would need a format change for every balancing tweak; four unit lanes own `tutorial/u*/**` and would collide with a game owner; balance data has a different review cycle (playtests) than curriculum; bosses and labs are lessons that do not belong to a tutorial unit. **No change to `tutorial/**`, `lessons/**` or the lesson format is required.** The game reads `tutorial/tutorial.json` (units, lesson ids, titles, pages), `tutorial/coverage.json` (sections) and `tutorial/figures.json` exactly as tutorial §10.10 specifies them. **One optional, non-breaking field is proposed to L-tutorial-core** (not needed to start): `"minutes": <int>` on each lesson entry of `tutorial.json` (estimated play time shown on the level card). Without it the card shows `about {2 × steps} min`.

Embedding: `build.rs` embeds `game/**/*.json`, `game/bosses/*/lesson.json`, `game/labs/*/lesson.json` and `game/bosses/*/reader.md` like lessons (learn D10), sorted by path; author override `BIONET_GAME_DIR`. Boss and lab lessons are added to the app's lesson list as entries with `source = Game` (§14.3).

### 13.2 Tree
```
game/
  campaign.json                 worlds in order, map graph, summit
  ranks.json
  badges.json                   static badges (generated ones come from campaign.json)
  coverage_game.json            Appendix A item -> node/badge ids (§9.2)
  worlds/w00_welcome.json … w07_phase_plane.json, summit.json
  bosses/<id>/lesson.json       (+ optional reader.md, widgets/, assets/ as in tutorial §10.10)
  labs/<id>/lesson.json         stub labs that are lessons
  minigames/<id>.json           one item per file
  review/distractors.json       numeric prediction distractors by step
  usability/*.json              persona scripts (owned by L-game-qa, §18)
  schema/*.schema.json          JSON Schema (draft 2020-12) of every file kind above
```
Every file has `"schema": 1`. Rust types use `#[serde(deny_unknown_fields)]` (content is embedded and checked; typos must fail).

### 13.3 World file (`game/worlds/w02_spike_springs.json`)
```json
{
  "schema": 1,
  "id": "w2",
  "unit": 2,
  "title": "Spike Springs",
  "tagline": "Charge a membrane until it fires.",
  "story": "The springs are full of charge. Learn to hold it, let it go, and make it spike.",
  "color": "info",
  "icon": "bolt",
  "pages": [41, 74],
  "nodes": [
    {"id": "bionet.tutorial.t02_01_charge_ohm", "kind": "level"},
    {"id": "bionet.tutorial.t02_05_if_neuron", "kind": "level",
     "stars": {"scientist_ratio": 0.6, "hint_allowance": 1, "master_extra": []},
     "bonus": [{"id": "fast_fit", "kind": "max_runs", "step": "match_tau", "n": 2, "medal": "silver",
                "text": "Fit the cell in 2 runs or fewer"}],
     "time_trial": [{"step": "match_tau", "gold_s": 40, "silver_s": 80, "bronze_s": 160}]},
    {"id": "bionet.lesson.01_lif", "kind": "lab", "attach_to": "bionet.tutorial.t02_05_if_neuron"},
    {"id": "mg_seq_fig2_10", "kind": "minigame", "attach_to": "bionet.tutorial.t02_08_euler_methods"},
    {"id": "bionet.game.boss.b2_spike_sculptor", "kind": "boss",
     "stars": {"hint_allowance": 2, "master_extra": [{"kind": "max_runs", "step": "m1_forty_hz", "n": 2}]},
     "bonus": [{"id": "no_hints", "kind": "no_hints", "medal": "silver", "text": "Beat the boss with no hints"}]}
  ],
  "reading_card": {"title": "Further reading for Chapter 2", "entries": [{"author": "…", "year": 0, "title": "…"}]}
}
```
Field rules (checked by `bionet-game-check`):
| Field | Rule |
|---|---|
| `id` | `w0`…`w7`; unique; order = `campaign.json` order |
| `unit` | equals the tutorial unit number; `pages` equal `unit.json` pages |
| `color` | one of `accent, kind_neuron, info, kind_synapse, kind_input, tab_docs, success, warning` |
| `icon` | one of the game icon names (§14.9) |
| `nodes[].kind` | `level` (must be a lesson id of this unit in `tutorial.json`, every one exactly once, in tutorial order), `boss` (exactly one per W1–W7, last on the path, lesson in `game/bosses`), `lab` (lesson id in `lessons/` or `game/labs`), `minigame` (file in `game/minigames`) |
| `attach_to` | optional nodes only; must name a level node of the same world |
| `stars` | optional; `scientist_ratio` in (0, 1], `hint_allowance` 0–3, `master_extra` items: `{"kind": "max_runs", "step", "n"}`, `{"kind": "max_total_runs", "n"}`, `{"kind": "bonus", "id"}`; steps must exist and be run steps |
| `bonus[]` | `kind` ∈ `max_runs{step,n}`, `max_total_runs{n}`, `no_hints`, `tight{step, condition, tol_factor ∈ (0,1)}`, `predict_all`; `medal` ∈ bronze/silver/gold; `text` ≤ 60 chars |
| `time_trial[]` | step must be a challenge; gold < silver < bronze seconds |
| `reading_card` | 1–8 entries; title-level only (tutorial §1.2) |

### 13.4 `campaign.json`
```json
{"schema": 1,
 "worlds": ["w0", "w1", "w2", "w3", "w4", "w5", "w6", "w7"],
 "edges": [["w0","w1"],["w1","w2"],["w2","w3"],["w3","w4"],["w4","w5"],["w5","w6"],["w4","w7"],["w6","summit"],["w7","summit"]],
 "summit": {"node": "bionet.game.boss.finale_model_chooser", "title": "The Summit",
            "tagline": "Pick the simplest model that answers the question.", "suggest_after": ["b1","b2","b3","b4","b5","b6","b7"]},
 "defaults": {"scientist_ratio": 0.6, "hint_allowance": 1, "boss_hint_allowance": 2,
              "review_daily": 5, "review_intervals": [1, 3, 7, 14, 30], "freeze_every": 7, "freeze_max": 2,
              "xp": {"star": 20, "prediction": 10, "quiz": 10, "boss": 50, "mg_first": 10, "mg_later": 5,
                     "review": 5, "review_daily_cap": 10, "daily_experiment": 15,
                     "medal": {"bronze": 5, "silver": 10, "gold": 20},
                     "figure": 5, "equation": 2, "glossary": 1}}}
```

### 13.5 `badges.json` and `ranks.json`
```json
{"schema": 1, "badges": [
  {"id": "sharp_eye_10", "title": "Sharp Eye", "desc": "Get 10 predictions right the first time.",
   "category": "campaign", "xp": 25, "hidden": false,
   "trigger": {"kind": "count", "of": "first_preds_right", "at_least": 10}},
  {"id": "synfire_chain", "title": "Domino Effect", "desc": "Build a chain of 4 groups that fire one after another.",
   "category": "discovery", "xp": 100, "hidden": true, "riddle": "Some chains pass a wave of spikes along.",
   "page": 33, "world": "w1", "trigger": {"kind": "detector", "id": "synfire_chain"}}
]}
```
Trigger kinds: `count {of, at_least}` with `of` ∈ `levels_done, bosses_done, total_stars, three_star_levels, clean_levels, first_preds_right, first_quiz_right, review_right, myth_cleared, best_streak, daily_done, medals, gold_medals, glossary, figures_passed, equations, tables, errata, reading, sequence_solved, examples_opened`; `world_done {world}`; `level_done {id}`; `coverage {fraction}`; `detector {id}` (§11.2 ids); `event {name}` (`skip_ahead`, `figure_match`, `saver`). Generated badges (`world:*`, `boss:*`) take titles from the world file (`badge_title` optional field, else "{title} Cleared") and the boss lesson title. `ranks.json`: `{"schema": 1, "ranks": [{"title": "Ion Channel Apprentice", "xp": 0, "text": ""}, …]}` (§5.2; thresholds strictly increasing, first is 0).

### 13.6 Mini-game file (`game/minigames/mg_seq_fig2_10.json`)
```json
{"schema": 1, "id": "mg_seq_fig2_10", "kind": "sequence", "title": "Put the program in order",
 "book": {"pages": [62], "figures": ["2.10"]}, "lesson": "bionet.tutorial.t02_08_euler_methods",
 "prompt": "These are the steps of the book's integrate-and-fire program. Put them in order.",
 "cards": ["Set the constants: tau, threshold, input.", "Start the voltage at rest.",
           "For each time step: move the voltage one exact step toward R times I.",
           "If the voltage passed threshold: write down the spike time.", "Reset the voltage.",
           "After the loop: plot voltage against time."],
 "explain": "The exact step uses the exponential, so the step size does not change the result."}
```
Other kinds: `hotspot_hunt {diagram: "<tutorial widget spec path>", prompts: [{text, hotspot}]}`; `spot_the_slip {page, claim, quote_words, question: {kind: "choice", options, correct} | {kind: "numeric", answer, tol, unit}, correction, lesson}`; `estimate {question, answer, unit, range: [lo, hi], explain, page, lesson}`.

### 13.7 `coverage_game.json`
`{"schema": 1, "items": [{"item": "1.1", "nodes": ["bionet.tutorial.t01_01_computing_element"], "badges": ["first_action_potential"]}, …]}` — 125 items, ids exactly as book-gap Appendix A.

### 13.8 Progress store (per profile; versioned; local only)
Paths (extending learn `storage::Paths`, §14.4):
```
<config>/profiles.json                    ProfileIndex
<config>/profiles/<profile id>/progress.json   learn/tutorial Progress (schema unchanged, tutorial §10.7)
<config>/profiles/<profile id>/game.json       GameProfile
```
`profiles.json`:
```json
{"version": 1, "active": "p-7f3a2c", "order": ["p-7f3a2c", "p-01b9e4"],
 "teacher": {"pin_hash": "9c1e…", "salt": "53a9…",
             "settings": {"game_features": "student_choice", "board_enabled": false, "show_streaks": true,
                          "timed_modes": true, "highlight_world": null, "review_daily": 5}},
 "imports": [{"profile_id": "p-…", "file_day": 20405, "path": "imports/p-….json"}]}
```
`game.json` (`GameProfile`, `#[serde(default)]` everywhere, unknown keys ignored so newer files open in older apps with data kept in a `extra: serde_json::Map` flatten field):
```json
{"version": 1, "id": "p-7f3a2c", "nickname": "Ada", "avatar": {"color": 2, "shape": "neuron"},
 "class_code": "7B", "created_day": 20400,
 "settings": {"game_features": true, "show_on_board": false, "timed_modes": false, "reduce_banners": false},
 "levels": {
   "bionet.tutorial.t02_05_if_neuron": {
     "best_stars": 3, "best": {"finished": true, "scientist": true, "master": true, "hints_used": 0,
       "answers_shown": 0, "preds_right": 2, "preds_total": 2, "runs_total": 5, "seconds": 412.0},
     "attempts": 2, "completions": 2, "first_done_day": 20401, "last_day": 20403, "seconds_total": 903.0,
     "medals": {"fast_fit": "silver"}, "trial_best_s": {"match_tau": 38.2}}},
 "first_preds": {"bionet.tutorial.t02_05_if_neuron/predict_peak": true},
 "first_quiz": {"bionet.tutorial.t02_05_if_neuron/0": true},
 "minigames": {"mg_seq_fig2_10": {"solved": true, "first_try": true, "day": 20402}},
 "badges": {"first_level": {"day": 20400, "seen": true}},
 "detector_memory": {"examples_opened": ["synfire_chain"], "fhn_runs": []},
 "codex": {"glossary": ["capacitance"], "figures": {"2.8a": {"state": "reproduced", "rmse": 0.012}},
           "equations": ["2.29"], "tables": ["2.2"], "errata": ["p57"], "reading": ["w2"]},
 "review": {"quiz:bionet.tutorial.t02_05_if_neuron:0": {"box": 1, "due": 20404, "right": 1, "wrong": 0}},
 "review_log": {"20403": 4},
 "daily": {"20403": {"experiment": "bionet.tutorial.t02_07_isi_fi/isi_2tau", "done": true}},
 "streak": {"current": 3, "best": 5, "last_active_day": 20403, "freezes": 0},
 "xp_log": {"20403": 85},
 "seen_rank": 2}
```
Rules:
- Written atomically with learn's `write_atomic` after every event that changes it (debounced to ≤ 1 write per 2 s, plus on exit and profile switch).
- `version` 1. Migration: `migrate(json) -> GameProfile` handles v1 only now; a file with a higher version is opened read-only with a toast `This profile was saved by a newer BioNet. Progress will not be saved.`
- v0 → v1 (first run): if `<config>/progress.json` exists and no `profiles.json`, create profile `Me`, copy `progress.json` into its folder, and derive `levels[*].best_stars = 1` for every completed lesson (finished only; no Scientist/Master because the details were not recorded) and `first_done_day = today`.
- Ids: `p-` + 6 hex digits from `splitmix64(now_ns)`.
- Reset (`Reset lesson progress…` in learn settings) resets the *active profile's* progress and game file after the same confirm.

---

## 14. App side (lane L-game-app)

### 14.1 Module layout (`crates/bionet-app/src/game/**`, all new)
```
game/mod.rs          GameState (owned by BioNetApp), GameCtx, emit(), frame hooks, public API (§14.3)
game/data.rs         serde types of game/** (§13), load_game_data(), embedded sources, validation errors
game/campaign.rs     Campaign: worlds and nodes resolved against tutorial manifest + lesson list; node_state(); prerequisites
game/score.rs        LevelAttempt, Stars, stars(), xp(), rank_of(), attempt_from_log()          (pure)
game/badges.rs       Badge catalog (static + generated), newly_earned(), award()                (pure)
game/detect.rs       SandboxSnapshot, DetectorMemory, every detector of §11.2, due()             (pure)
game/review.rs       Leitner deck, item sources, due_items(), answer(), streak touch(), today_utc() (pure)
game/profile.rs      ProfileIndex, GameProfile, load/save/migrate, profile paths, PIN hash      (pure + I/O)
game/teacher.rs      exports (student JSON, class CSV, summary CSV, class JSON), import/merge, board rows (pure)
game/minigame.rs     MiniGameRun for the 4 kinds (state + check), UI body
game/copy.rs         every learner-facing Rust string of the game layer as `pub const` (one place for the lint)
game/icons.rs        painted game icons (§14.9)
game/ui/map.rs       world map screen
game/ui/card.rs      level card
game/ui/strip.rs     level strip inside the Lesson tab + HUD lines
game/ui/celebrate.rs game section of the celebration card
game/ui/banner.rs    banner queue (badges, rank-up, streak)
game/ui/cabinet.rs   badges, discoveries, codex, figure album
game/ui/profile.rs   welcome card, profile chip and menu, profile screen, class board
game/ui/review.rs    daily practice modal
game/ui/teacher.rs   teacher view
game/persona.rs      [cfg(all(test, feature = "mock"))] persona runner for usability scripts (§18)
game/playthrough.rs  [cfg(all(test, feature = "mock"))] scripted playthroughs (§16.3)
game/shots.rs        [feature mock] game screenshot scenes (§16.2)
game/testdata/       fixture campaign "Practice World" (§16.3), owned by L-game-app
```
`lib.rs`: `pub mod game;` (one line). No new crate dependencies.

### 14.2 State
```rust
pub struct GameState {
    pub data: GameData,                 // parsed game/** (errors listed in data.errors, shown in the teacher view and logs)
    pub campaign: Campaign,             // rebuilt when lessons/catalog/availability change
    pub index: ProfileIndex, pub profile: GameProfile, pub progress_dir: Option<PathBuf>,
    pub log: Option<AttemptLog>,        // events since LessonStarted for the active lesson
    pub screen: GameScreen,             // Closed | Map{world} | Profile | Cabinet{tab} | Review(ReviewSession) | Teacher{tab, unlocked} | MiniGame(MiniGameRun)
    pub banners: VecDeque<Banner>, pub celebration: Option<GameCelebration>,
    pub detect_mem: DetectorMemory, pub detect_last_s: f64,
    pub enabled: bool,                  // G-D7 resolved from teacher + profile settings
    dirty_since: Option<f64>,
}
pub enum LaunchFrom { Map, CourseList, LessonPicker, DailyExperiment, Review }
```

### 14.3 Public API used by the app and L-tutorial-ui consumers
```rust
impl GameState {
    pub fn load(paths: &Paths, lessons: &[LessonEntry], tutorial: Option<&TutorialManifest>) -> GameState;
    pub fn emit(&mut self, ev: GameEvent, now_s: f64, today: i64) -> Vec<GameOut>;   // the only mutation entry point
    pub fn course_decor(&self) -> tutorial::decor::CourseDecor;   // stars/boss marks for L-tutorial-ui's course map
    pub fn level_meta(&self, lesson_id: &str) -> Option<LevelMeta>;  // for the strip and HUD
    pub fn sandbox_tick(&mut self, snap: &SandboxSnapshot, now_s: f64, today: i64) -> Vec<GameOut>;
}
pub enum GameOut { OpenLesson{id: String, step: Option<usize>, from: LaunchFrom}, OpenReference{lesson: String, anchor: Option<String>, page: Option<u32>},
                   OpenFigure{figure: String}, Toast(String), Save }
```
`BioNetApp` gains `pub game: GameState` and applies `GameOut` after the frame's panels (same pattern as `LessonEvent`). Boss and lab lessons are appended to `app.lessons` with a new `LessonEntry.source: LessonSource { Builtin, Tutorial, Game }` field (scoped grant in `lesson/run.rs`; default `Builtin`).

### 14.4 Events the lesson runner and the app must emit (hooks; scoped grants)
```rust
pub enum GameEvent {
    LessonStarted { lesson: String, from: LaunchFrom },
    StepEntered { lesson: String, step: String },
    PredictionLocked { lesson: String, step: String, verdict: Option<bool> },       // Some when observe is empty
    PredictionGraded { lesson: String, step: String, correct: bool, guess: Option<f64>, answer: Option<f64>, tol: Option<f64> },
    HintShown { lesson: String, step: String, index: usize },
    AnswerShown { lesson: String, step: String, kind: StepKind },
    ExperimentFinished { lesson: String, step: String, passed: bool },               // non-demo runs only
    StepDone { lesson: String, step: String, kind: StepKind },
    LessonCompleted { lesson: String, steps_available: Vec<String> },
    QuizAnswered { lesson: String, index: usize, correct: bool },                    // every click; first click decides
    LessonLeft { lesson: String, completed: bool },
    // from L-tutorial-ui's TutorialOut queue (§15)
    ReferenceOpened { lesson: String, anchor: Option<String> }, FigureViewed { figure: String },
    FigureReproduced { figure: String, passed: bool, rmse: Option<f64> }, EquationExplained { eq: String },
    GlossaryOpened { term: String }, TableOpened { table: String }, ErratumOpened { page: u32 },
    WidgetAnswered { lesson: String, widget: String, correct: bool },
    // app / sandbox
    ExampleOpened { id: String }, NetworkSaved, StructuralEdit, EngineError { code: String },
    MiniGameSolved { id: String, first_try: bool }, ReviewAnswered { item: String, correct: bool }, ReviewSessionEnded { answered: u32 },
}
```
Exact call sites (L-game-app edits these lines only; each is one `self.game_emit(..)` call, where `fn game_emit(&mut self, ev)` in `game/mod.rs` forwards to `self.game.emit` with `now_s` and `today_utc()`, and queues `GameOut`):

| File (owner today) | Function | Event |
|---|---|---|
| `lesson/run.rs` (app) | `start_lesson` end | `LessonStarted` (from = `self.pending_launch.take().unwrap_or(LessonPicker)`) |
| `lesson/run.rs` | `enter_step` end | `StepEntered` |
| `lesson/run.rs` | where `LockGuess` is applied | `PredictionLocked` with `prediction_verdict(step, state)` |
| `lesson/run.rs` | `finalize` (non-demo) | `ExperimentFinished`; for prediction steps also `PredictionGraded` |
| `lesson/run.rs` | `show_answer` | `AnswerShown` |
| `lesson/run.rs` | where `MoreHint` increments `hints_shown` | `HintShown` |
| `lesson/run.rs` | step-done rule (§12.5 learn) | `StepDone` |
| `lesson/run.rs` | completion in `lesson_tick` | `LessonCompleted` |
| `lesson/run.rs` | `leave_lesson` | `LessonLeft` |
| `lesson/celebrate.rs` | option click | `QuizAnswered` |
| `app.rs` | example open, save success, structural edit (undo record of add/connect/delete), engine `Event::Error` | `ExampleOpened`, `NetworkSaved`, `StructuralEdit`, `EngineError` |
| `app.rs` | after `pump_engine`, when no lesson is active | `game.sandbox_tick(&snapshot)` (snapshot built only when `detect::due`) |
| `app.rs` | after the tutorial panel returns | forward each `TutorialOut` as the matching `GameEvent` |

Helpers added in `lesson/run.rs` (scoped grant): `pub fn prediction_verdict(step: &Step, st: &StepState) -> Option<bool>` (the same rule the panel uses for "You got it!"; the panel is changed to call it, so there is one definition), `LessonRun::fast_forward(i)` (marks steps `< i` done for this run without progress writes; used by the daily experiment), `LessonEntry.source`. In `lesson/celebrate.rs`: `celebration_ui` gains `extra: Option<&mut dyn FnMut(&mut egui::Ui)>` drawn between `Remember:` and the quick check, and the title is taken from a `title: &str` argument (default `LESSON COMPLETE!`). In `lesson/panel.rs`: one call `crate::game::ui::strip::level_strip(ui, &cx.game)` at the top of the active-lesson body (`LessonUiCtx` gains `game: Option<&GameStripCtx>`). In `lesson/hud.rs`: two optional lines from `GameStripCtx` under the hint button and under "Show me the answer" (§4.4), plus the Time Trial timer row.

`AttemptLog` collects these events; `score::attempt_from_log(&log, &lesson, &meta) -> LevelAttempt` is pure. Stars are final at `LessonCompleted`; `QuizAnswered` after that only updates quiz XP and review boxes.

### 14.5 Screens and placement
- **Entry points.** Top bar (menu row, right of the Tutorial button that L-tutorial-ui adds): Ghost icon+label button `Play` (game icon Map, colour `warning`), hidden when the game layer is off. Onboarding card (learn §15.1) gains a third Primary-trailing button `Play the book` next to `Start lesson 1` (keep learn's visible text `Start lesson 1`). The tutorial course map header shows a small `Map` link when the game is on.
- **World map screen** (`GameScreen::Map`): replaces the central area and the side dock while open (top bar stays; Escape or `Back to the lab` returns). Layout at ≥ 1100 px:
```
┌ header: avatar+nickname · rank title · XP bar ─────── streak chip · Daily practice (3) · Badges 12/72 · Teacher ┐
├ world list (260 px) ┬ world path (snake, scrolls vertically) ──────────────────────────┬ level card (340 px) ┤
│ W0 Welcome Lab  3/3 │  Spike Springs · Chapter 2 · pp. 41–74       [Reference]        │ LEVEL 5 · W2       │
│ W1 Cortex City 14/24│  (1)──(2)──(3)──(4)──(5)                                          │ The integrate-     │
│ W2 Spike Springs ▸  │                        │                                          │ and-fire neuron    │
│ …                   │  (10)─(9)──(8)──(7)──(6)  ◇ lab   □ mini-game                     │ pp. 53–56 · 12 min │
│ Summit              │   …                         [BOSS]                                │ stars criteria …   │
└─────────────────────┴───────────────────────────────────────────────────────────────────┴ [Play] [Reference] ┘
```
  < 1100 px: world list becomes a horizontal chip row above the path; the level card becomes a bottom sheet (height 220).
  - World list card: world icon tile (24 px, world colour on its `_soft` pair where one exists, else `bg_sunken`), title bold 14, `{stars}/{max} stars` muted 12, a thin progress bar (world colour). A `Your class is here` flag chip when the teacher highlights the world.
  - World header: overline `CHAPTER {n} · pp. {a}–{b}`, title 20 bold in world colour, tagline muted, ghost `Reference` button (opens the Reference at the chapter's first lesson).
  - Path nodes per §3.3–3.4; hover tooltip: full title, kind, best stars; keyboard: arrow keys move the focus ring along the path order, Enter opens the card, Space plays.
- **Level card**: overline `LEVEL {k} · {world}` (or `BOSS` / `LAB` / `MINI-GAME` in the world colour); title bold 17; `Reference, pp. a–b` ghost link (G-D9); `about {minutes} min`; "You will learn:" + the lesson's learning goals (max 3); star criteria rows (painted star + text, earned rows `success` check): `Finished`, `Scientist: get {⌈0.6·P⌉} of {P} predictions right`, `Master: solve it yourself, at most {h} hint(s)` (+ master_extra texts); bonus medals rows; best result line `Best: {stars} of 3 stars · {attempts} tries · {minutes} min`; soft-lock notice (§3.3); buttons Primary `Play` / `Play again`, Secondary `Time Trial` (only if available), ghost `Spot the slip` / mini-game buttons attached to this level.
- **Lesson tab strip** (inside learn's Lesson tab, top, only for campaign levels when the game is on): one row: world chip, `Level {k}`, three small star outlines that fill live as criteria are still reachable (outline `warning` = still reachable, filled after completion, faint = no longer reachable this try), and a muted line `This try can still earn {n} stars`. Click → expands a 3-row criteria list.
- **Celebration** (learn's overlay, game section via `extra`): after `Remember:` the game draws: three stars popping in (§14.7), the criteria with check marks, `+{xp} XP` count-up, rank bar with `{rank} → {next}`, chips `New badge: {title}` (max 3, then `+{n} more`), `Unlocked on the map: {next level title}` and `Reference, pp.` link. Buttons stay learn's; with the game on, `Back to lessons` reads `Back to the map` when the lesson was launched from the map.
- **Banner queue**: one at a time, top-centre, 380 px, `overlay_frame` with a world-colour or `warning` stripe: painted icon (badge shape / flame / rank chevron) + title bold 15 + text 13. Never during a capture or a demo; queued until the celebration closes.
- **Badge cabinet** (`GameScreen::Cabinet`): tabs `Badges {n}/72`, `Discoveries`, `Codex`, `Figure Album`. Badge tile 184 × 84: shape icon 28 px (earned in category colour, else `text_faint`), title bold 13.5, description 11.5 muted, earned date. Codex: counters and lists (glossary words with links, equations, tables, errata, reading cards). Figure Album: grid of 114 cards by chapter (figure number, title summary from `figures.json`, mode badge S/W/D, state: not yet / viewed / reproduced with RMSE), click → `OpenFigure`.
- **Profile screen** §12.2, **Daily practice** §10.3, **Teacher view** §12.4, **Mini-game modal** §8.3 (560 px card, `Check`, `Show me` (reveals and marks solved-later), `Close`).

### 14.6 Integration with learn's lesson panel and the Tutorial workspace
- The game never runs a lesson itself: `GameOut::OpenLesson` → `app.start_lesson(entry)` for builtin/game lessons, or L-tutorial-ui's `open_lesson(id, step)` for tutorial lessons (so the Reference scrolls along, tutorial §10.9). `pending_launch` records the `LaunchFrom`.
- Learn's progress (`progress.json`) and tutorial progress stay the truth for "steps done / lesson completed"; the game file stores attempts, stars and everything game-only. On load, a lesson completed in `progress.json` without a game record gets `best_stars = 1` (covers play with the game layer off).
- With the game layer off, no hook changes behaviour: events are still logged into the profile (so turning it on later shows earned stars), but no strip, banner, star or XP is drawn.

### 14.7 Animations (all with `anim::AnimUntil`; reduce motion = static final state at once)
| Animation | Duration / easing | Reduce motion |
|---|---|---|
| Star pop (celebration) | each 0.45 s, start 0.3 s apart, scale 0.6 → 1.0 with `ease_out_back` (`game::ui::ease_out_back`, PiSim formula), fill fades in | stars drawn filled at once |
| Spark burst per earned star | 0.6 s, 10 dots from `splitmix64` | none |
| XP count-up | 0.9 s, linear | final number |
| Rank bar fill | 0.6 s, cubic_out | final width |
| Banner | in 0.35 s (y −60 → 14, cubic_out), dwell 3.5 s, out 0.35 s | appears at y 14 for 4 s, no slide |
| Map `UP NEXT` pulse | 2 s total (2 cycles, ring alpha) when the map opens | static ring |
| Node unlock reveal (after returning to the map) | 0.5 s padlock fade, ring colour fade | instant |
| World list progress bar | 0.3 s (ui-polish PROGRESS_S) | instant |
The map requests no repaint when idle (ui-polish §17 rule); tests `game::shots::tests::map_idle_no_repaint`.

### 14.8 Colours and theme (ui-polish tokens only)
Stars `warning` (earned) and `text_faint` (not); XP numbers `info`; rank title and bar `accent`; streak `tab_lesson`; boss medallion ring 3 px world colour + inner ring `warning`; medals bronze `#B0763A`, silver `#A9A3BC` (= kind_other), gold `warning` — bronze is the only new colour: it is used only for a filled medal shape next to the word `Bronze`, never as text (non-text ≥ 3:1 on `bg_raised`: Dark 4.37, Light 3.82, computed with the ui-polish §4.6 formula; `game::icons::tests::medal_contrast` recomputes it with `contrast.rs`). High contrast theme: all game colours come from the HC token set; bronze → `#FFB000` outline + the word.
Every coloured element also has a shape or text: star outlines vs filled stars, open vs closed padlocks, node shapes by kind, status words on chips.

### 14.9 Painted game icons (`game/icons.rs`, same conventions as ui-polish §8)
`GameIcon { Map, Flask, Brain, Bolt, Synapse, Gate, Wave, Tree, Spiral, Crown, LockOpen, LockClosed, Flame, Snowflake, Shield, Hexagon, BookBadge, Medal, Trophy, Chevron, AvatarNeuron, AvatarSynapse, AvatarAxon, AvatarSpike, AvatarStar, AvatarWave }`, `ALL` list, pure `shapes(icon, c, s, col)`, test `every_game_icon_has_shapes` (bounds as ui-polish's test). Stars use ui-polish `Icon::Star` (filled) plus a game `star_outline` shape.

### 14.10 Accessibility
- Every node, badge tile and button has an AccessKit label (`resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, label))`): e.g. `Level 5, The integrate-and-fire neuron, done, 2 of 3 stars`, `Badge Domino Effect, hidden`.
- Full keyboard play of the map, cards, review, mini-games (sequence: Up/Down move the selected card).
- Text scale (learn D11 zoom) applies; map cells scale with it; level titles never truncated in the card.
- Reduce motion (§14.7), high contrast (§14.8), colour never alone.
- `Game features` off for learners who find it distracting; `reduce_banners` per profile shows badges only in the cabinet, no pop-ups.

---

## 15. What L-tutorial-ui must include (requirements for its plan; tutorial §10)

L-tutorial-ui owns `crates/bionet-app/src/tutorial/**`. The game depends on the tutorial module, never the reverse. L-tutorial-ui must provide:

1. **Course-map decoration input** (`tutorial/decor.rs`):
   ```rust
   #[derive(Clone, Debug, Default)]
   pub struct CourseDecor { pub rows: BTreeMap<String /*lesson id*/, RowDecor>, pub units: BTreeMap<u8, UnitDecor>, pub show: bool }
   #[derive(Clone, Debug, Default)]
   pub struct RowDecor { pub stars: Option<u8> /*0..=3*/, pub boss_after: Option<String> /*boss title shown as an extra row after this lesson*/, pub chip: Option<String> }
   #[derive(Clone, Debug, Default)]
   pub struct UnitDecor { pub world_title: Option<String>, pub stars: (u32, u32) }
   ```
   `tutorial::map` takes `Option<&CourseDecor>`; when `show` is true each lesson row draws up to 3 small painted stars (ui-polish `Icon::Star` 10 px in `warning`, outlines `text_faint`) right of the page chip, and unit headers show `{world_title} · {a}/{b} stars`. Boss rows are clickable and emit `TutorialOut::OpenGameLevel(id)`. With `None` or `show == false` the map looks exactly as specified in tutorial §10.2.
2. **Outbound event queue** `pub enum TutorialOut { OpenGameLevel(String), ReferenceOpened{lesson, anchor}, FigureViewed{figure}, FigureReproduced{figure, passed, rmse}, EquationExplained{eq}, GlossaryOpened{term}, TableOpened{table}, ErratumOpened{page}, WidgetAnswered{lesson, widget, correct}, LessonOpened{lesson, from_map: bool} }` returned by its panel functions (same pattern as `LessonEvent`). Figure ids as in `figures.json`, equation ids as the book numbers ("2.29"), table ids ("2.2").
3. **Open APIs** callable by the app: `open_lesson(app, id, step: Option<usize>)`, `open_reference(app, lesson, anchor: Option<&str>, page: Option<u32>)`, `open_figure(app, figure)`, `lesson_availability(id) -> Availability { Available, NeedsJulia, ComingSoon }` (the same computation as tutorial §10.8, public so the map and the course list never disagree), `glossary_terms() -> &[GlossaryEntry]`, `figures() -> &[FigureEntry]`, `manifest() -> &TutorialManifest`.
4. **"Reference" naming (G-D9)**: the reader tab label is `Reference` (Icon::Book); every reader page header shows `Maida, Brain Simulation, pp. X–Y`; `open_reference` with `page` scrolls to the first anchor whose `:::book pages=` range contains it.
5. **No own reward UI**: no stars, XP, badges or streaks in the tutorial module; progress marks (done/current/not started) stay as tutorial §10.2.
6. **Never lock** lessons (tutorial §2.3); keep the muted "We suggest…" rows.
7. **Headless helpers** (feature `mock`) for scenes: `debug_open_tutorial(app)`, `debug_open_lesson(app, id)` that work without Julia for R0 lessons.
8. **Top bar slot order**: the `Tutorial` button is placed so that the game's `Play` button can be added directly to its right (L-game-app adds it in `filemenu.rs` with a scoped one-line grant).
9. **Widget verdicts**: widgets with a graded answer (stepper predictions, explorer targets, `widget_answer` metric) report `WidgetAnswered`.

---

## 16. Tests

### 16.1 `crates/bionet-game-check` (test-only crate, L-game-content; modelled on bionet-tutorial-check)
- `schemas_valid`: every file under `game/` parses into its Rust type from `crates/bionet-game-data` (a tiny serde-only crate owned by L-game-app and delivered first, step 1 of §17.3, so the checker does not depend on egui); the JSON Schemas in `game/schema/` are documentation for authors and editors (no JSON-Schema crate is added), and `schemas_match_types` asserts every top-level and nested field name in a schema exists in the Rust type and vice versa (a schema is walked as plain `serde_json::Value`).
- `campaign_consistent`: 8 worlds in order, edges acyclic, summit reachable, colours and icons valid.
- `every_lesson_is_a_node`: each lesson id of `tutorial/tutorial.json` exactly once as a `level` node in its unit's world, in tutorial order; missing lesson files → warning, not failure, until wave G2 ends (env `GAME_CHECK_STRICT=1` turns warnings into failures; set by L-audit / T4).
- `bosses_and_labs_validate`: each `game/bosses/*/lesson.json` and `game/labs/*/lesson.json` passes `Lesson::from_json` + `validate_with_components` (catalog from `components/*.bn` + builtins).
- `r0_bosses_pass_on_ref`: bosses/labs with `engine: any` play their reference solution on bionet-ref and pass (same harness as `bionet-lessons-check`); `julia_bosses_pass` (ignored unless `BIONET_JULIA=1`) through `bionet-book-check`.
- `boss_reference_earns_three_stars`: the simulated perfect learner (correct predictions, solution values, no hints) satisfies the boss's `master_extra` (runs = 1 per step by construction).
- `appendix_a_complete`: 125 items in `coverage_game.json`, ids exactly book-gap's, every referenced node/badge exists.
- `minigames_valid`: sequence 4–9 cards; hotspot prompts reference hotspot ids existing in the tutorial widget spec; slip quotes ≤ 25 words and ≤ 2 quotes per level including the lesson's own (tutorial copyright rule); estimate answer inside range.
- `badges_consistent`: unique ids, valid triggers, detector ids known (`bionet_game_data::DETECTOR_IDS`), XP ∈ {25, 50, 100}; count = 72 with the generated ones.
- `rank_reachable`: top rank XP ≤ 70 % of the maximum campaign XP computed from the data (no reviews).
- `writing_level`: every learner-facing string (titles, taglines, stories, descriptions, riddles, mini-game texts) mean ≤ 12.5 words per sentence, none > 30.

### 16.2 App unit tests (`game::*::tests`)
- `score`: star rules (each criterion true/false; no predictions → ratio 1; hidden steps not counted; master_extra kinds); best-attempt selection and tie-breaks; `xp` from a hand-built profile (each source once; review daily cap 10; prediction XP only on first lock; quiz XP only first click); `rank_of` at every threshold ±1.
- `badges`: one test per trigger kind, generated world/boss badges, `newly_earned` never repeats an awarded badge.
- `review`: Leitner moves (right/wrong per box), due ordering, item entry rules of §10.2, streak `touch` (same day, next day, gap covered by freezes, reset, freeze earned at 7, cap 2, clock backwards), daily cap.
- `detect`: each detector with a synthetic `SandboxSnapshot` (true case and a near-miss false case), `sandbox_authored` rules, `due` timing.
- `profile`: round-trip; unknown keys kept; newer version → read-only; v0 → v1 migration (completed lessons → 1 star); atomic write via learn `write_atomic`; PIN hash verify.
- `teacher`: CSV headers exact (§12.5), escaping of commas/quotes in nicknames, import merge (newer replaces older), board rows (opt-in filter, top 10 + you, most improved positive only).
- `campaign`: node states of §3.3 with fake availability; soft locks never block `OpenLesson`.
- `copy::tests::copy_lint` (sentence length) and the ui-polish glyph tests cover `src/game/**` automatically.
- `icons`: `every_game_icon_has_shapes`, `medal_contrast`.

### 16.3 Scripted playthrough of a whole world (`game::playthrough`, feature mock, RefClient)
Fixture `crates/bionet-app/src/game/testdata/practice_world.json`: world `practice` with level nodes `bionet.lesson.00_basics`, `01_lif`, `02_synapses`, `03_noise`, `04_balance`, `05_stdp` and boss node `bionet.lesson.06_wta` (all R0, already played by learn's playthrough harness `play()`; the fixture loader allows any lesson as a boss, the real-world rule of §13.3 applies only to `game/worlds/*`). Defaults: scientist 0.6, hint allowance 1. Facts of the fixture (counted from the files): 18 predictions (14 choice, 4 numeric), 18 quiz questions (01_lif has none), 5 challenge steps (01, 02, 03, 04, 06), hints available in 01, 02, 03, 04, 06.
Driver: learn §16 `play()` extended with a `Learner` policy (`prediction: Right|Wrong|RightExcept(set)`, `hints: map step→n`, `show_answer: set`, `quiz: FirstTryRight|FirstTryWrong`), emitting the same events as the UI paths, on one fixed day `D`.

| Learner | Policy | Expected stars per level (00,01,02,03,04,05,06) | Total stars | XP | Rank | Badges (exact set) | Review deck after (due D+1 / due D+3) |
|---|---|---|---|---|---|---|---|
| P1 Perfect | all right, no hints, no answers, quiz first try right | 3,3,3,3,3,3,3 | 21 | 420 + 180 + 180 + 50 + 300 = **1130** | Synapse Wrangler | first_level, world:practice, boss:practice, boss_1, shiny_5, self_starter, sharp_eye_10, quiz_10 | 0 / 18 |
| P2 Struggling | every prediction wrong (choice: first wrong option; numeric: answer + 10·tol), "Show me the answer" on every manipulation and challenge, all hints opened, quiz first click wrong then right | 1,1,1,1,1,1,1 | 7 | 140 + 0 + 0 + 50 + 150 = **340** | Membrane Tinkerer | first_level, world:practice, boss:practice, boss_1 | 39 (18 quiz + 7 myth + 14 pred) / 0 |
| P3 Mixed | perfect except: 01_lif 1 hint on its challenge; 02_synapses 2 hints; 03_noise only 1 of 3 predictions right (2 choice wrong) | 3,3,2,1,3,3,3 | 18 | 360 + 160 + 180 + 50 + 300 = **1050** | Synapse Wrangler | first_level, world:practice, boss:practice, boss_1, shiny_5, self_starter, sharp_eye_10, quiz_10 | 3 (myth:03 + 2 pred) / 18 |

Assertions: every level completed for every learner (stars never block); `best_stars` per level as in the table; XP and rank exactly as in the table; badge set exact; deck counts exact; then advance the day to D+1 and open daily practice for P2: 5 items offered, answering all right moves them to box 1 with due D+4 (D+1 + 3), XP +25, streak `Grew(2)`; P1 replays 03_noise with wrong predictions → best stars stay 3, XP unchanged (no farming, no loss). A second test `playthrough_game_off`: same as P1 with the game layer off → the profile still records 21 stars, no banner was queued, no strip drawn.
`world_playthrough_tutorial_w1` and one per world (`#[ignore]` until that unit's lessons and boss are embedded): the reference learner on the real world file earns 3 stars on every available level and the boss; expected XP is computed by the checker from the data and compared.

### 16.4 Headless screenshot scenes (`game::shots`, both themes, ui-polish §19 harness; names prefixed `game_`, registered by one line in `shot.rs`)
| Scene | Setup | Expected texts |
|---|---|---|
| game_welcome | first start, game on, no profiles | `Who is playing?`, `Nickname`, `Start`, `Skip` |
| game_map | fixture profile P3 after play, map on `practice` | `UP NEXT` absent (all done), `Synapse Wrangler`, `Daily practice`, `Badges` |
| game_map_fresh | new profile, real campaign, map on W2 | `Spike Springs`, `UP NEXT`, `pp. 41–74`, `Reference` |
| game_level_card | W2 level 5 selected | `LEVEL 5`, `Scientist`, `Master`, `Play`, `Reference, pp. 53–56` |
| game_soft_lock | W3 level selected with W2 unfinished | `We suggest finishing`, `Play anyway` |
| game_coming_soon | a W5 level with L-cable missing | `Coming soon` |
| game_strip | lesson 02_synapses active from the map | `This try can still earn 3 stars` |
| game_hud_hint | 01_lif challenge, one hint shown | `Master star: 1/1 hints used` |
| game_celebration | P1 finishing 06_wta (boss kind) | `BOSS DEFEATED!`, `XP`, `New badge`, `Remember:` |
| game_celebration_rm | same with reduce motion | same texts; `anim_until` not active |
| game_banner | badge earned, banner visible | `Badge` title text of `first_level` (`First Spike`) |
| game_cabinet | P1, cabinet badges tab | `Badges 8/72`, `Domino Effect` absent, `???` |
| game_codex | figure album tab | `Figure Album`, `2.8` |
| game_profile | profile screen P3 | `Synapse Wrangler`, `XP to`, `Badges` |
| game_review | P2 at D+1, daily practice open | `Question 1 of 5`, `from` |
| game_minigame_seq | `mg_seq_fig2_10` open | `Put the program in order`, `Check` |
| game_board | board enabled, 3 local profiles opted in | `This week`, `Everyone learns at their own speed` |
| game_teacher | teacher unlocked, class tab | `Class`, `Misconceptions`, `Export class CSV` |
| game_narrow | map at 1024 px | world chips row, level card as bottom sheet: `Play` |
| game_high_contrast | map in High contrast | `Spike Springs` |
Plus tests: `map_idle_no_repaint` (after 3 s on the map: `last_repaint_delay > 1 s`), `celebration_anim_bounded` (anim_until ends ≤ 4 s after open), `scenes_text_covered` (ui-polish glyph test extends automatically).

---

## 17. Lanes and waves

### 17.1 Lanes (disjoint ownership)
| Lane | Owns | Scoped grants outside owned paths | Size | Opus plan? |
|---|---|---|---|---|
| **L-game-content** | `game/**` except `game/usability/**`; `crates/bionet-game-check/**` | none | L | no (this plan) |
| **L-game-app** | `crates/bionet-app/src/game/**`; new crate `crates/bionet-game-data/**` (serde types of §13, shared with the checker) | one line each in `lib.rs`, `shot.rs` (scene registration), `filemenu.rs` (Play button), `onboarding.rs` (Play the book button); `app.rs` (field, frame calls, event forwarding, `GameOut` application); `storage.rs` (profile paths, `Paths::with_profile`); `build.rs` (embed `game/**`); `main.rs` (`--profile`); `lesson/run.rs`, `lesson/celebrate.rs`, `lesson/panel.rs`, `lesson/hud.rs` (exactly the hooks and helpers of §14.4); `settings.rs` (the `Game features` checkbox); `Cargo.toml` of bionet-app (path dep on bionet-game-data) | L–XL | no (this plan) |
| **L-game-qa** | `game/usability/**`; `docs/reports/game-usability.md` | none (runs the persona runner from L-game-app) | M | no |
| **L-game-docs** | `docs/guide/student-guide.md`, `docs/guide/teacher-guide.md`, `docs/guide/img/**` | none | M | no |

Coordination with existing lanes: L-tutorial-ui owns `src/tutorial/**` (provides §15); L-instruments owns `src/instruments/**` and `plots.rs` (untouched by the game); unit lanes own `tutorial/u*/**` (read only); L-tutorial-core owns schemas/manifest (optional `minutes` field, §13.1); L-lessonfmt owns `bionet-lesson` (no change needed). `crates/bionet-app` sequencing (book-gap §4): ui-polish → L-instruments → L-tutorial-ui → **L-game-app**; L-game-app rebases on L-tutorial-ui and never runs concurrently with another lane editing `app.rs` or `lesson/**`.

### 17.2 Waves
| Wave | Starts after | Work |
|---|---|---|
| **G0** | now (parallel to tutorial T0–T1) | L-game-content: schemas, `campaign.json`, `ranks.json`, `badges.json`, `coverage_game.json` (125 rows), world files W0–W7 + summit with every tutorial lesson id from tutorial §2.4 (lesson files may not exist yet), boss B1 and lab S1 (both R0) with pinned values, all `estimate` and `spot_the_slip` items, `bionet-game-check` (warnings for missing lessons). L-game-app part 1: `bionet-game-data` crate and the pure modules `score`, `badges`, `review`, `detect`, `profile`, `teacher`, `campaign` (with fake availability) + all their unit tests + the fixture playthrough of §16.3 **without UI** (driving events directly). |
| **G1** | ui-polish, L-instruments, L-tutorial-ui merged | L-game-app part 2: hooks (§14.4), storage per profile, all screens (§14.5), animations, accessibility, scenes (§16.4), fixture playthrough through the real runner. L-game-content: B2 (R0 parts + julia M2), B4 (R0j), labs S2, S6 (widgets), sequence puzzles for chapters 2 and 4, review distractors for units already authored. |
| **G2** | per unit: when that unit's lessons are merged (tutorial T1–T3) | L-game-content per world: finalize node `stars`/`bonus`/`time_trial` (time-trial thresholds measured by L-game-qa), remaining sequence and hotspot items, bosses B3 (after L-plasticity/L-ch3plast), B5 and B6 (after L-cable/L-ch56), B7 (after L-ch7 + L-instruments), Finale (after B4, B5, B7 content exists; cases hidden by `requires` until then), labs S3–S5. Enable the per-world `world_playthrough_tutorial_w*` tests. |
| **G3** | G1 done; repeat after each G2 world | L-game-qa: usability sessions (§18), balancing report (XP curve, rank timing, hint usage), fixes filed as NEEDS to L-game-app/L-game-content. L-game-docs: guides and screenshots (§19). |
| **G4** | everything | with L-audit/T4: `GAME_CHECK_STRICT=1` green, all world playthroughs un-ignored, coverage 125/125 pointing at existing nodes. |

### 17.3 Ordered steps for L-game-app (each ends with its verification)
1. `bionet-game-data` types + serde tests → `dn1-build check`; nextest `-p bionet-game-data`.
2. `score`, `badges`, `review` + tests → nextest `-p bionet-app game::score game::badges game::review`.
3. `profile`, `teacher`, `detect`, `campaign` + tests → nextest `game::`.
4. Fixture playthrough without UI (event-driven) → nextest `game::playthrough::event_only`.
5. Storage per profile + migration (scoped `storage.rs`) → nextest `storage:: game::profile`.
6. Hooks in `lesson/**` + `app.rs` forwarding → nextest `lesson:: game::playthrough` (learn's playthroughs must stay green).
7. Map, card, strip, HUD lines, celebration section, banners → scenes `game_map*`, `game_level_card`, `game_strip`, `game_hud_hint`, `game_celebration*`, `game_banner`.
8. Cabinet, profile, review, mini-games, board, teacher → remaining scenes.
9. Accessibility labels, keyboard map navigation, reduce motion, high contrast → `map_idle_no_repaint`, `celebration_anim_bounded`, `game_high_contrast`.
10. End of lane: clippy + full suite together (rust-builds rung 4); `--headless --shot all --theme both --contact-sheet` and attach the contact sheets for the coordinator.

---

## 18. Usability-test protocol (lane L-game-qa)

### 18.1 Scripted headless sessions (personas)
Persona scripts are JSON in `game/usability/<persona>.json`: a list of actions (`open_map`, `select_world`, `open_level`, `play_level {policy}`, `open_reference`, `daily_practice {answers}`, `open_cabinet`, `teacher_unlock {pin}`, `export`, `advance_day`, `shot {name}`) run by `game::persona` (L-game-app) through the real app with RefClient and the fixture plus every R0 tutorial level available at the time. Each action logs time, visible texts and any toast; each `shot` writes PNGs (Dark and Light) to `dist/usability/<persona>/`.

| Persona | Who | Script (summary) | What we look for |
|---|---|---|---|
| **Nia, novice student (13)** | never used a simulator; reads slowly; text scale 1.2 | first start → welcome card → `Play the book` → W0 level → W1 level 1 with 2 wrong predictions and a hint → celebration → map → tries a soft-locked W3 level (expects the suggestion, chooses `Go to …`) → daily practice next day | finds Play within 1 step; never sees a block; understands why she got 2 stars (card criteria texts visible); messages kind; reading load per screen |
| **Leo, game-minded student (14)** | wants stars, speed, secrets | perfect W0–W1 run → Time Trial on a challenge → cabinet discoveries riddles → sandbox: opens `synfire_chain` example (no badge), edits it (badge), builds an E/I network → board (opted in) | reward pacing (a badge or rank-up within the first 20 minutes), discoverability of hidden badges, no exploit (replay farming gives no XP) |
| **Ms. Ortiz, teacher** | class of 25 on 8 shared PCs | creates class code, sets PIN, turns board off and streaks on, highlights W2 → creates 3 student profiles via scripts with different policies → imports 2 student export files → misconceptions tab → exports class CSV and summary CSV | settings findable; CSV opens in a spreadsheet (columns as §12.5); misconception list matches the scripted wrong predictions; privacy defaults (board off, notes not exported) |

### 18.2 Heuristic evaluation checklist (filled per release for every game screen)
1. Visibility of status: stars, XP, rank and streak are visible where decisions are made (map header, card, strip).
2. Match with the real world: book terms and page refs everywhere; world names make sense with the chapter.
3. User control: Escape/Back leave every screen; replays never lose a best result; "Play anyway" on soft locks.
4. Consistency: ui-polish tokens, buttons and icons only; same star look everywhere.
5. Error prevention: destructive actions (remove profile, reset progress) confirm with Danger buttons.
6. Recognition over recall: criteria texts on the card and the strip; riddles for hidden badges.
7. Flexibility: map and course list both work; keyboard everywhere; game features can be switched off.
8. Minimalist design: ≤ 3 star criteria lines; banners one at a time; no more than 3 badge chips in the celebration.
9. Help users recover: wrong predictions lead to review cards and Reference links, not penalties.
10. Help and documentation: `Reference, pp.` on every level; student guide link in Help.
11. Fairness (§1.1): no star/XP gating; hints and Show me always present; no loss framing.
12. Accessibility: contrast (tests), reduce motion (tests), text scale 1.6 without clipping, AccessKit labels, colour never alone.
13. Reading level: copy lint passes; spot-read 10 random strings aloud.
14. Performance: map idle no repaint; celebration ≤ 4 s of animation; 60 fps on the map with 25 nodes.

### 18.3 Screenshots to capture (per persona run and for the report)
All §16.4 scenes in Dark and Light plus: Nia's soft-lock card, Nia's 2-star celebration, Leo's Time Trial timer, Leo's discovery banner (`Domino Effect`), the board with 3 entries, the teacher misconception tab, the map at 1024 px and at text scale 1.6, High contrast map. Contact sheets via `--contact-sheet`.

### 18.4 Live sessions (when people are available)
Think-aloud, 30 minutes per student, tasks: "Start the game and finish one level", "Find out why you did not get 3 stars", "Find a hidden badge's riddle", "Practise yesterday's questions"; teacher: "Find which misconception most of the class still has; export the class table". Measures: task success, time, errors, SUS questionnaire (target ≥ 75), and one open question "What would make you come back tomorrow?". Results go into `docs/reports/game-usability.md` with the heuristic checklist.

---

## 19. Documentation plan (lane L-game-docs)

- **Student guide** `docs/guide/student-guide.md` (~12–15 reading level): 1 Getting started (profile, map, Play); 2 How stars work (the three criteria, hints and Show me are fine); 3 Predict then run; 4 Bosses, labs and mini-games; 5 Badges and discoveries (no spoilers for hidden badges); 6 Daily practice and streaks (freezes); 7 The Reference (how the book and the game fit together; page refs); 8 Sandbox tips; 9 Settings (game features off, reduce motion, text size, high contrast); 10 Your data stays on this computer; exporting for your teacher.
- **Teacher guide** `docs/guide/teacher-guide.md`: classroom setup on shared PCs (profiles, `--profile` shortcuts), class code, PIN (and its limits), class settings, the map vs the book (the book as reference, worlds = chapters, the coverage table of §9 condensed into a "which level covers which section" appendix generated from `coverage_game.json` + `tutorial/coverage.json`), reading the class table and misconception tab, exports (CSV columns explained), importing student files, privacy and fairness choices, suggested lesson plans (one world ≈ 2–4 lessons of 45 minutes; bosses as end-of-chapter labs).
- **Screenshots**: generated, never hand-made: `bionet-app --headless --shot game_all --theme both --out-dir docs/guide/img` (L-game-app adds the alias `game_all` = every `game_` scene). The guides reference `img/dark/<scene>.png` (light versions for print). Regenerated in G3 and G4; a check in `bionet-game-check::guide_images_exist` asserts every image path used in the guides exists.
- **In-app**: Help menu gains `Student guide` and `Teacher guide` entries that open the guides in the Docs tab (rendered by the existing docs panel Markdown subset; L-game-app adds the two entries).

---

## 20. Risks and decisions for the coordinator

### 20.1 Risks
1. **Content not shipped yet** (49 tutorial lessons need lanes): the map shows `Coming soon` nodes; bosses hide steps by `requires`. Players can still finish every shipped world.
2. **Balancing**: XP and rank thresholds are estimates; G3 measures real pacing and may retune `ranks.json` and `campaign.json` defaults (data only).
3. **Hook churn in `lesson/**`**: several lanes touch the app crate; mitigated by the strict sequencing of §17.1 and one-line hooks.
4. **Detectors on large networks**: bounded window and the 2 s cadence keep cost < 2 ms; `detect::tests::budget_10k` asserts it in release on dn1 once.
5. **Shared PCs**: profiles are not private from each other; the welcome card says so (`Anyone on this computer can open this profile.`).
6. **Over-gamification**: the game-off switch, opt-in board and calm defaults; the usability protocol checks it.
7. **Julia-only content on the practice engine**: `needs_julia` node state with a Reference link, never an error.

### 20.2 Decisions requested
| # | Decision | Recommendation |
|---|---|---|
| G-Q1 | Accept the separate `game/**` tree and the four lanes | Accept (G-D1, §17). |
| G-Q2 | Per-profile progress folders (moves learn's `progress.json` per profile; old file left in place) | Accept (G-D6, §13.8). |
| G-Q3 | Scoped grants to L-game-app in `lesson/{run,celebrate,panel,hud}.rs`, `app.rs`, `storage.rs`, `build.rs`, `main.rs`, `filemenu.rs`, `onboarding.rs`, `settings.rs`, `shot.rs` | Accept, exactly the hooks of §14.4 and §17.1. |
| G-Q4 | Add the small crate `crates/bionet-game-data` | Accept (keeps the checker independent of egui). |
| G-Q5 | L-tutorial-ui includes §15 in its plan (decor input, `TutorialOut`, open APIs, "Reference" tab name) | Accept before L-tutorial-ui starts. |
| G-Q6 | Optional `minutes` field in `tutorial.json` (L-tutorial-core) | Accept as optional; not blocking. |
| G-Q7 | Boss titles use `BOSS DEFEATED!`; learn's `LESSON COMPLETE!` stays for ordinary levels | Accept (learn's scenes stay green). |

## Coordinator rulings (2026-11-13)
G-Q1 … G-Q7 are ACCEPTED as recommended. L-tutorial-ui is running now and has been told to implement §15. The companion book path is `tutorial/nnBook2015_main.pdf` (folder renamed to lowercase).
