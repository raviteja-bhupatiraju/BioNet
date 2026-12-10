# fix4-content lane log (polish round: memory retune, new path challenges)

Branch `fix4-content`, worktree `dn1:~/code/BioNet-rd-fix4-content`, display 188. Helpers: `dn1:~/fix4content188/probe.sh`
(path_probe wrapper) and `dn1:~/code/fix4content188/` (`t.sh` targeted nextest, `full.sh` full suite, `gen.py` + `s*.py`
calibration networks, `gen_new.py` generator of the four new challenges, `brake_edit.py` the Stage 4 memory edit).

## Done
- **1. Calmer memories (~45 spikes a second, all seeds).** Why fast before: a fast (5 ms) excitatory loop on a group of
  identical cells is all-or-none (every cell fires together, at the refractory limit, or the loop dies), and an
  excitation-only loop has no stable state below ~100/s. What works (Wang 1999/2002): a slow loop (80 ms, NMDA-like)
  plus inhibition that grows with the memory's rate.
  - 4.3, 4.4: memory 40 -> 20 cells, loop AllToAll 0.15 nS / 80 ms, a given **Brake** group (10 cells; memory -> brake
    10 inputs per cell at 1 nS; brake -> memory Inhibit 15 nS). On-state 40-49/s over seeds 1-5. 4.3's "Make it yours"
    starts at 0.08 (dies), passes from about 0.12, hint "Try 0.15". 4.4's eraser starts at 0.2 (memory stays on),
    passes from about 0.5, hint and base "3" (range now 0-10, step 0.1). Texts name the brake; 4.3's Under the hood now
    says our cells fire like real ones (20-50/s) because brakes hold them down, and explains the slow links.
  - **Canvas loops** (`defaults.rs`, a canvas-lane file, kept minimal): an Excite link from a group onto itself gets
    `tau_syn` 80 ms (`LOOP_TAU_SYN`) and strength `LOOP_NS / fan-in` (3 nS: 0.15 for 20 cells), and takes no share of
    the group's excitation; Inhibit makes it an ordinary brake, back to Excite (or from Learn) restores the loop
    defaults. Test `a_loop_gets_the_slow_memory_push`.
  - Light switch: memory 20 cells with the brake given ("The memory already has its brake"). Hints: loop; eraser of
    about 10 neurons, OFF excites it, it inhibits the memory; then the strengths. Shelf strengths pass (40-43/s).
    Solution network = the shelf build. Canvas test `light_switch_passes_from_its_hints_through_the_canvas`.
  - Remember the winner: the referee's brake 4 -> 15 nS, so it holds the winner calm; shelf loops (0.15) pass
    (A 47-49/s, B, C 0; 0.12-0.3 passes). Hint 3: "try 0.2". Canvas test now drags three loops with no tuning and checks
    20 < A < 100.
  - Project "Remembers a short cue": its check counts spikes in the last 300 ms, so it does not depend on the rate (no
    change). Build hint 1 says "a memory (a loop of 20 neurons with a brake group)". Coach P002's memory note and the
    concept card now say brakes calm real memory cells and that a small brake group does the same here.
- **2. Pattern detective** re-rated Hard (level 3). It is one move (three shelf Learn links) and the thinking is in
  *Explain it*; making it "real design" (e.g. a hum too weak to train) needs new calibration and would add a fiddly
  number rather than an idea. Crib row says so.
- **3. Four new challenges** (built-in engine, `tutorial/path.json`, each with a solution network, the reference
  playthrough and the do-nothing control of `path.rs`, and a canvas test from the hints that first fails at shelf
  strengths: `*_passes_from_its_hints_through_the_canvas` via `passes_from_hints`):
  - Stage 2 **Count to two** (level 2): a tap fires at 100, 120 and 400 ms; tap -> output must fire after the second
    quick tap only. Shelf 25 nS fires on one tap; 16-20 passes, hint "about 18".
  - Stage 2 **Fast drummer** (level 2): a Steady beat at 10/s then 50/s (protocol at 1000 ms); quiet for the slow beat,
    >= 10 spikes for the fast one. 14-20 passes, hint "about 17".
  - Stage 3 **Attention gate** (level 2): message (Random spikes all along) and attention (500-1000 ms) into one
    output. Shelf links share (1.5 each), so the message alone leaks through (8/s); message about 1 (0.5-1) passes.
  - Stage 3 **Heartbeat** (level 2): a pushed heart cell ticks 52/s; the vagus (Random spikes from 1000 ms) must slow
    it to <= 25/s but >= 10/s with an Inhibit link. The shelf's 6 nS almost stops it (4/s); 3-4 passes, hint "3.5".
  - Levels are honest: each is one or two links and one number (the Teacher's table had ★★★ for three of them).
  - Teacher-guide crib rows, the extra-challenge list and the student-guide stage table updated; HTML re-rendered.
- **4. Textbook-track numbers**: a Textbook lesson now reads "TEXTBOOK 1.3" (card overline), "Textbook 1.3" (title
  bar, window title, breadcrumb), "Textbook 1.3: title" (celebration), "Goes with Textbook lesson 2.5" (extra labs).
  I chose "Textbook 1.3" over "Ch 1 · 1.1" because the path's Go deeper lines already say "Textbook lesson 1.7" and the
  unit number is the chapter. The Textbook map itself keeps bare numbers (it is the Textbook). Course content unchanged.
- `path_probe` takes a lesson file path (`PATH_PROBE=/path/lesson.json`), used for the calibration networks.

## Verified
- Path tests (parse, cards fit, lint, seeds, need-the-learner, manifest): green.
- Full workspace suite after merging main (fix4-canvas, fix4-shell): **1775 passed**, 3 skipped (1763 before the merge).
- Real app, display 188, fresh profile (`.scratch/redesign/shots/fix4-content/`): Challenges lists 21 (Count to two,
  Fast drummer under Stage 2; Attention gate, Heartbeat under Stage 3; Pattern detective "Hard") (`02`, `16`).
  Played all four new challenges from their hints with clicks and drags: Count to two fails at the shelf's 25 nS with
  "One tap alone fires the output: make the link weaker", passes at 18 (`04`, `05`); Fast drummer passes at 17 (quiet
  for 10/s, 25 spikes for 50/s) (`08`); Attention gate fails at shelf 1.5/1.5 (8/s before attention), passes with the
  message link at 1 in Details (30/s during, 0 before and after) (`11`, `13`); Heartbeat fails at the shelf's 6 nS
  (4/s, "The heart almost stops"), passes at 3.5 (52/s before, 18/s after) (`18`, `19`).

## Commits
`50608f8` memory retune, `4996c72` new challenges + re-rating + wording, `02baee5` Textbook numbers, `daeb039` HTML,
merge of main `e3dc422`, then this log.

## Left / notes for the coordinator
- `defaults.rs` (canvas lane) changed for the memory loop; fix4-canvas merged cleanly.
- The memory lessons' given brake makes the on-state ~45/s; a project memory without a brake still fires a few hundred
  a second (the Coach's neutral note now suggests a brake group).
- Seen in passing, not mine: Domino 4 opened once with its two groups drawn tiny near the canvas bottom (`14`).
- README "Not done" item 2 can drop the four challenges (Heartbeat, Attention gate, Count to two, Fast drummer).
