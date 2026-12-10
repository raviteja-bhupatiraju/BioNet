# BioNet redesign — what happened overnight (2026-11-26 → 27)

**Start here.** This folder records how BioNet was redesigned for the goal you set: *a bright high-school student, alone and without the book, learns it easily, never gets lost, and ends up designing their own creative networks; and a teacher can teach with it.*

## The result in one paragraph

BioNet now opens on **Home** with one button — *Make your first neuron fire · Start*. One click puts a single neuron on the **Bench** with a Push dial; turn it and the cell fills, fires and the goal ticks, live, in about 20 seconds. From there a learner-ordered **Path** of 5 stages (Spark · Connect · Circuits with a job · Decide and remember · Learn) teaches by building: from lesson 1.2 the student places parts and draws links themselves, every stage ends in build **Challenges**, and the path ends in an **Open project** where the student picks a behaviour (take turns, coincidence, rhythm, memory, wave, brake, learning), builds it from scratch, the app verifies that behaviour on their own circuit, and they hand it in. The 78-lesson book course is kept intact as the optional **Textbook track**; all research tools (protocols, sweeps, instruments, export, engines) are behind one labelled **Lab tools** switch. A teacher gets a Class view, hand-in files, path progress CSV, an eight-period unit plan and a projector mode.

## How it was done

1. **Diagnosis (3 Opus agents, independent):** a Critic played a fresh 16-year-old in the real app (via a scripted X display on dn1), a Designer mapped the information architecture, a Teacher audited all 78 lessons. Their reports: `critic/`, `designer/`, `teacher/` (`01-*`).
2. **Debate:** each read the others and answered (`*/02-response.md`, `*/03-response.md`); the Designer and Teacher revised their proposals.
3. **Decisions and spec:** `decisions.md` (D1–D14, the calls I made on your behalf) and `spec.md`.
4. **Build:** five parallel Opus implementation lanes (engine, shell, home, canvas, content) in git worktrees on dn1; logs in `lanes/*.md`.
5. **Review → fix, twice:** fresh Critic/Designer/Teacher agents drove the integrated app (`review-1/`, `review-2/`), cross-checked each other (`review-1/*-response.md`), and fix lanes addressed every finding (`review-1/fix-round-1.md`, `review-2/fix-round-2.md`, logs `lanes/fix-*.md`, `lanes/fix2-*.md`).
6. **Final review:** `review-3/` (see "Status" below).

## Status (2026-11-27, 09:45)

**Verdicts from the final review round (`review-3/`, three fresh Opus agents driving the real app):**

- **Critic:** the 12 acceptance tests for "a 16-year-old alone": **8 PASS, 4 PARTIAL, 0 FAIL** (round 1: 4 PASS, 2 FAIL). First spike in 2 actions (Start, turn the dial); zero save/preserve dialogs for learners; guessing never costs anything; the student builds by lesson 1.2; "take turns" and "fires only when two inputs arrive together" built from a blank bench; the capstone checks the behaviour the student chose and rejects a wrong circuit with a useful reason. The partials: one Coach suggestion competing with the next step in one design, a few words before explanation, Home vs Teacher view counting, and the hand-in bugs (fixed afterwards, see below).
- **Designer:** **≈ 87% of the goal** (65% in round 1, 80% in round 2). Live first lesson, real-time runs, per-neuron voltage lanes, visible learning on Learn links, one accent per screen, light theme and projector mode work.
- **Teacher:** **"Yes"** — a bright 16-year-old alone could design, build, measure, test and explain circuits of their own (reflexes, brakes, rhythms, referees, memories, trained reflexes) in about 9 class periods, without the book. A teacher could run the unit from the teacher guide.

**Fixed after the final review** (lanes `fix3-a` … `fix3-d`, each verified in the real app and by tests; not re-reviewed by a fourth round):
photosensitivity (no part of the canvas flickers more than 3×/s — a test measures it), hand-in data loss (resumed work keeps its checks; re-opening finished work restores it; hand-ins never overwrite each other), Explore lists only examples the running engine can run (Julia keeps warming in the background), a wrong-kind link is always fixable, the Coach no longer calls a memory loop "out of control", the prediction test is a fixed 4 s run, overlapping/duplicate links are visible or refused, Underdog's hints lead to an allowed solution, 900×600 layout, teacher guide (9-period plan, crib for every challenge).

**Build health:** whole workspace `cargo check` clean (0 warnings), **1757 tests pass, 0 fail** (baseline before the redesign: 932). 143 commits on dn1 (`~/code/BioNet-rd`, `git log 31a341c..main`); 232 files changed. The source in this folder is identical to that `main` (checksum-verified) and compiles (`dn1-build check`).

**Not run:** the Windows shipping build and installer (`scripts/build-release.ps1`, `make-installer.ps1`) — long and single-threaded; run them when you want to ship. The new `tutorial/path/**` content is embedded at build time like the rest of `tutorial/`.

## Polish round (after you started trying it, 2026-11-27 ~10:00–11:30)

Lanes `fix4-canvas`, `fix4-shell`, `fix4-content` (logs in `lanes/`) worked through the reviewers' "later" lists: parts no longer jump after a drop, the Coach bar no longer covers parts, backward links stay on screen, Learn is offered only where it is taught, one-cell inputs drawn compactly, near-threshold cells no longer look lit; one progress count for Home and Teacher view, Scope opens on Voltage where a step watches voltage, Home/Challenges polish, plainer result lines and Explore notes; memory circuits calmed to ~40–49 spikes/s (slow loop + brake), Pattern detective re-rated Hard, four new challenges, Textbook lessons numbered "Textbook 1.3". **1775 tests pass**, 155 commits, copied to this folder. One sighting not yet investigated: Domino 4 once opened with its groups drawn tiny near the bottom of the canvas.

## Owner-requested features and close-up (2026-11-27 afternoon)

- **Complete the circuit** (D15, lane `fix5-complete`): every build step, challenge and the project has an always-available button (and Ctrl+Shift+Enter) that places whatever is still missing so the student can run it; challenges and hand-ins record "completed by the app", the end card invites "Now try it yourself". A data-driven test completes every build step in the path and checks it passes.
- **Path runs on the built-in engine** (D8, lane `fix6-engine`): on a PC with Julia, path lessons, challenges, the project and a free bench of built-in parts still run on the engine they were calibrated on; Julia stays warm for the Textbook track, Julia-only parts and Lab tools.
- **Final state:** `main` at `f81bda1`, **164 commits**, 259 files changed; whole workspace `cargo check` clean, **1788 tests pass, 0 fail**. Every lane branch verified merged (ancestry check). Copied to this folder (checksum-identical) and to the trial build `C:\code\BioNet-try` (launchers "Try as a new student.cmd" / "Continue my trial.cmd"; trial data stays in its `trial-data\`).

## Where things are

- **The code** is copied back into this folder (`/mnt/c/code/BioNet`). The redesign was developed in a git repository on dn1 (`~/code/BioNet-rd`, branch `main`, ~110+ commits since the baseline commit `31a341c`), which keeps the full history if you want it (`git log`, `git diff 31a341c`).
- **Backup of the pre-redesign source:** `/mnt/c/code/BioNet-backup-2026-11-26-pre-redesign.tar.gz`.
- **Screenshots** of every review step: `.scratch/redesign/shots/`.
- **Guides:** `docs/guide/student-guide.md` and `teacher-guide.md` were rewritten for the new product (HTML in `docs/html/`).
- **Tests:** the whole workspace suite passes on dn1 (see Status for the final count); the new path lessons each have a reference playthrough test in `crates/bionet-tutorial-check/tests/suite/path.rs`.

## Not done / worth your attention

1. **Decisions to confirm** — `decisions.md` D1–D14. The big ones: the book course is now the optional *Textbook track* (intact, unchanged content) and the main path is learner-ordered (D1); stars/XP/ranks/streaks are hidden (game data and the teacher CSV kept) (D3); Excite / Inhibit naming (D7); the core path runs on the built-in engine, which gained `single_spike`, `regular_input`, `adaptive_lif`, `exp_curr(_inh)`, timed Random spikes and Learn-link weight read-out (D8).
2. **Path content not written** (need the Julia engine): optional lessons 1.2b "A real spike up close" and 3.5 "Neuron personalities". (Heartbeat, Attention gate, Count to two and Fast drummer were added in the polish round.)
3. **Later polish** ranked by the reviewers: `review-3/designer.md` ("later polish"), `review-3/critic.md` (L1–L9), `review-3/teacher.md` ("later"). Notable: memory circuits fire fast (~250/s; noted honestly in the lessons), some challenges are still capture-graded rather than live, at 1180 px a lesson has no room for the Details panel (the link chip covers it), dated work backups in `.work` aren't surfaced in the UI, Textbook-track lessons still number "1.1" like path lessons.
4. **Verified only by tests, not by eye:** the switch to a Julia engine that finishes warming *after* the 8 s fallback (Julia always started in time on dn1).
5. **Kept on purpose:** `dn1:~/code/BioNet-rd` (the full git history of the redesign), `/mnt/c/code/BioNet-backup-2026-11-26-pre-redesign.tar.gz` (pre-redesign source), `.scratch/redesign/shots/` (the screenshots the reports reference), `C:\code\BioNet-try` (your trial build). Delete them when you no longer need them. The temporary lane worktrees, review snapshots, build dirs and driver state on dn1 were removed at close-up.
6. **Known engine edge:** a bench that mixes Excite/Inhibit links into a Tiring neuron with a Julia-only part switches to Julia, which can't run that link (rare; needs a Julia conductance synapse into generated neurons).
