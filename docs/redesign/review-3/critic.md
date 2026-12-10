# Critic, final review round 3

Tree `BioNet-review3`, display 171, fresh profile, 1440x900, plus checks at 1180x800 and 900x600. About 130 interactions:
- lessons 1.1 (all of it), 1.2 (build and guess), 1.3 (build, guess, Restart lesson) and 2.1 (link, guess, at 1180 and 900);
- Explore, with one "Start here" example opened and run;
- the free bench: 1→1, take turns from blank, and a coincidence detector from a blank bench;
- the capstone end to end: Plan it → pick → build → fail → fix → pass → explain → predict → hand in. Then a deliberately wrong circuit, leave and Continue, re-open after finishing, a second hand-in, and the Teacher view.

Screenshots are in `.scratch/redesign/shots/review3-critic/NN-*.png`, written below as `#NN`. My helper script was private (`scratchpad/critic3_171/c.sh`) and drove display 171 only.

One harness note: hand-ins go to the real `~/BioNet/Hand-ins` on dn1, not to the fresh profile, so the Teacher file list also shows other reviewers' files. My second hand-in overwrote my first (finding M2). I restored the good file from a copy afterwards.

## 1. Verdict

1. Close to the goal. The whole arc works for a student alone: a live first spike in 2 clicks, guided builds in 1.2, 1.3 and 2.1, take-turns and coincidence from a blank bench, and a capstone where the student picks a behaviour and the app tests that behaviour.
2. The capstone check is now real. A wrong circuit is rejected with a reason a 16-year-old can act on, for example "One input alone… Test one input alone too" or "Your neuron also fires when no two inputs arrive together" (`#71`, `#105`).
3. Two work-keeping bugs remain around the hand-in, and both hit the teacher's view of the project:
   - a project resumed after a break hands in "Checks: none";
   - re-opening a finished project, then pressing Hand in again, overwrites the good hand-in with a blank one.
4. Explore's "Start here" list sends students into examples the built-in engine can't run: three red engine-code toasts on an "Easy" card (`#126`).
5. Fix those three (all S–M), and this is ready to hand to students. Everything else is polish.

## 2. Acceptance tests (critic/01-audit.md §5): final scorecard

| # | Test | R1 | R2 | **R3** | Evidence |
|---|---|---|---|---|---|
| 1 | First spike ≤3 clicks, ≤60 s | PASS | PASS | **PASS** | Start, then one drag of the Push dial: the neuron fires live, the goal ticks and there is no Run. About 20 s after Start; no name modal (`#02`, `#03`). |
| 2 | One next step | PARTIAL | PARTIAL | **PARTIAL** | Fine in lessons: Next is disabled until the build is done, and the accent is on the card's Run. In the project, the Coach's "Give it a steady push (300 pA)" takes the accent while the student is building a coincidence circuit (`#69`). After a failed coincidence run, the Coach still offers that push, and it makes the circuit wrong (`#74`, `#78`). In 1.1 "Make it yours", the card says "…change something, and run again" while the run is live (`#15`). |
| 3 | No researcher dialogs | PASS | PASS | **PASS** | No dialog through Next, Home mid-lesson, Restart lesson (`#33`), Space, Ctrl+N, opening an example, hand-in or Teacher view. The example did raise raw engine errors (`#126`, M3), but those are toasts, not dialogs. |
| 4 | Guessing is safe | PASS | PASS | **PASS** | Wrong guesses get "Not quite. One spike is a small message. Watch how far the listener's line moves." (`#122`), with no penalty. |
| 5 | One run control per context | PASS | PARTIAL | **PASS** | Before Lock in, the bar Run, Step and Restart are disabled, and Space toasts "Lock in your guess first. Then Run shows what happens." (`#05`, `#120`). After Lock in there is one Run (`#121`). |
| 6 | Words before use | FAIL | PARTIAL | **PARTIAL** | Result lines now read well: "12 times a second each", "uneven gaps", "0.8 mV above rest" (`#31`, `#122`). Still leaking: the project's key words "spike · threshold" while the card says firing line (`#80`); the example's What to watch says "b_a", "tau_a", "Probe" (`#126`); the link chip offers Learn in Stage 1–2 and shows "0.7 nS" (`#31`, `#120`); raw engine codes "build_failed", "probe_failed" (`#126`). |
| 7 | Student builds by lesson 3 | PARTIAL | PASS | **PASS** | 1.2: drop a Neuron on the ghost (`#19`). 1.3: drop Random spikes and draw a link onto the group's body (`#28`, `#29`). 2.1: draw the link (`#119`, `#120`). |
| 8 | No silent failure 1→1 | PASS | PASS | **PASS** | Bench: 2 Neurons, an Excite link and the Coach push; the target fires (`#41`, `#42`). |
| 9 | Take turns | PARTIAL/FAIL | PASS | **PASS** | Blank bench, about 10 interactions: 2 Tiring neurons, pick Inhibit, link both ways, Coach push ×2 → lockstep (`#50`). Coach "a little less push (270 pA)" → alternation at about −70 mV (`#51`, `#52`). No toasts. |
| 10 | Coincidence via plain search | PARTIAL | PASS (caveats) | **PASS** | Searching "at a time" finds only One spike (`#53`). The shared default is 15 nS per link. "Restart (2 s)" runs from 0 and keeps the whole run in view (`#57`). Together → it fires (`#57`); 60 ms apart → quiet (`#59`). The round-2 caveat about the 2 s window is gone. New caveat: after the quiet run the Coach says "Neuron 1 has not fired yet – Give it a steady push", which is wrong advice for this circuit (`#59`). |
| 11 | One learning map | PARTIAL | PARTIAL | **PARTIAL** | Stage counts disagree. Home says Spark "1 of 6 done", which counts lessons plus the featured challenge; Teacher view says "1/5 · challenges 0/3" (`#61`, `#110`). "Path 1/27" doesn't count the finished project (`#96`). Breadcrumbs read "My network: My network 2" and "My network: Me: Your own network" (`#46`, `#114`). |
| 12 | Capstone is design | FAIL | PARTIAL | **PARTIAL (works; two data bugs)** | Works: the Plan it pick list (`#65`, `#66`); a blank bench; behaviour-specific failures (`#71`, `#74`, `#105`); a pass (`#79`); the explanation, prediction and What next; the hand-in shows "Picked: …", all 5 answers and the student's layout in Teacher view (`#113`, `#114`). Broken: after a resume, the hand-in says **Checks: none** (`#113`, M1). Re-opening a finished project wipes the work (M2). |

**Score: 8 PASS, 4 PARTIAL, 0 FAIL.** Round 2 was 7 PASS / 5 PARTIAL; round 1 was 5 / 5 / 2 FAIL.

## 3. Round-2 findings: status

### Critic N#

| ID | Status | Evidence |
|---|---|---|
| N1 work loss on Continue | **Fixed** for unfinished work, **new damage** next to it | Answers, the draft, positions and the pick all come back. The work file's md5 is unchanged by reopening (`#84`, `a901762e…` before and after). Two new bugs sit next to it: M1 (checks lost) and M2 (re-open after finishing). |
| N2 guess-step Run | **Fixed** | `#05`, `#120`, `#121` |
| N3 2.1 bump invisible | **Fixed** | The Listener's lane is zoomed in, and the bump fills it (`#122`) |
| N4 1.3 text vs raster | **Fixed** | "They no longer march in step… some spikes still line up by chance" (`#31`) |
| N5 "Make it yours" latch | **Fixed** | At 400 pA the tick goes and the line reads "57 times a second" (`#15`) |
| N6 Restart / Rewind | **Fixed on the bench, partly in the project** | Bench: "Restart (2 s)" from 0, with the whole run in the Scope (`#57`, `#59`). Project step 6 ("Test a prediction") uses the old free-running Restart: it ran to 6440 ms, and the window showed "No spikes in this time window" (`#88`). I had to pause by hand to see the spike at 1000 ms (`#89`). |
| N7 capstone checks the design | **Fixed** | `#71`, `#74`, `#79`, `#105` |
| N8 fake input voltage | **Fixed** | The tooltip reads "1 source of spikes · click to select" (`#68`); clicking opens Details and adds no trace (`#58`) |
| N9 accent on a failing Run | **Partly** | Fixed on the bench. In the project, the Coach's push takes the accent before the inputs are linked, and pushing is the wrong design for coincidence (`#69`) |
| N10 clipping | **Partly** | 1440 project build card: "About this lesson" and the "Not yet…" banner are cut under the pinned block (`#71`, `#74`). 900x600, 2.1 guess: the verdict and explanation are not visible, and the bump is on the hidden Voltage tab (`#123`). 1180: OK (`#116`–`#122`). |
| N11 words | **Mostly fixed** | Only the project's "threshold" key word was seen left (`#80`). Walker was not re-tested. |
| N12 Textbook "needs the full engine" | **Cause still present** | Learners fall back to the built-in engine for good after 8 s (`app.rs:1538`, `hostclient.rs:210` `FALLBACK_OFFER_S`). This same cause breaks Explore (M3). |
| N13 smaller | **Partly** | The link chip still stays open into the guess step, offering Excite, Inhibit and Learn (`#31`, `#120`). The Coach still says "gets no input" right after a drop, now with the accent (`#69`). Free-bench sizes are fixed (`#46`). |

### Designer DN#

| ID | Status | Evidence |
|---|---|---|
| DN1 voltage lanes | **Fixed** | `#118`, `#122`, `#52` |
| DN3 strobe | **Fixed** | At 57/s the neuron shows a steady glow, not a flashing disc (`#15`) |
| DN4 900x600 | **Partly** | `#123` (see N10) |
| DN5 result lines | **Fixed** | `#31`, `#79`, `#122` |
| DN6 "IN THIS STEP" | **Fixed** | 1.2 says "Its push is set to 350. A has 250." (`#18`) |
| DN7 free-bench sizes and labels | **Fixed** | Sizes and labels are fine (`#46`). Side effect: the refit after a drop moves parts in the middle of a gesture (L4). |
| DN8 pink recolour | **Fixed** | "Tiring neuron 1 only brakes now, so it turns pink…" (`#47`) |
| DN11 axis in seconds | **Fixed** | `#15`, `#52` |
| DN13 "Just watch" | **Not fixed** | 1.3 and 2.1, step 1 (`#33`, `#116`) |
| DN2, DN9, DN10, DN14 | **Not re-tested** | |

### Teacher R#

| ID | Status | Evidence |
|---|---|---|
| R4b rate badges | **Fixed** | `#50`, `#56`. Side effect: the badge truncates "One spik" (`#58`, `#106`). |
| R6 Remember line | **Fixed** | `#91` |
| R8 Hand in on its own line | **Fixed** | `#91` |
| R10 nameless student in Class | **Fixed** | "Me (no name yet)" (`#110`) |
| T5 hand-in keeps the design | **Fixed** | The file's `network` has links 16/16/10 nS, and `network_after_test` has 40 nS (my step-6 change) |
| R1–R3, R5, R7, R9, R11 | **Not re-tested** | The Learn link looks dashed on the shelf (`#46`) |

## 4. Capstone, played as a student

1. **Plan.** "My circuit does": "…fires only when two signals arrive at the same moment" (`#64`). Plan it: I picked "Fires only when two inputs arrive together" and listed the parts (`#66`). Done waits for a pick. Good.
2. **Build from blank.** Two One spikes, one Neuron and two Excite links (`#70`). Run. ✗ "Test one input alone too: give one input a time when the other one is silent." (`#71`). Exactly the scientist's lesson, in plain words.
3. **Add a lone input.** A third One spike, When = 1000 ms. Run. ✗ "Your neuron never fires: make its links stronger, or let two inputs arrive together." (`#74`). Cause: adding the third link silently re-split the first two from 15 to 10 nS (`#73` "Excite · weak"), so a circuit that worked stopped working. The Coach offered "Give it a steady push": wrong for this design.
4. **Fix.** Links 1 and 2 set to 16 nS. Run. ✓ "Nice work! Your circuit does what you planned." (`#79`).
5. **Explain, predict, reflect.** I left for Home mid-explanation; Continue brought back the draft and the layout (`#84`). Prediction: link 3 at 40 nS, before 1 spike, after 2 (`#89`). Finish → "Project done", Remember line, Hand in (`#91`, `#92`).
6. **Teacher.** Picked, all answers and Open the network with my layout (`#113`, `#114`). But **Checks: none** (M1).
7. **Wrong circuit, same behaviour.** I pushed the detector neuron (258 pA). ✗ "Your neuron also fires when no two inputs arrive together." (`#105`). Rejected, with a precise reason.

## 5. Must-fix before handing to students

**M1. A resumed project or challenge hands in with "Checks: none".** Engine/home, size S.
- Evidence:
  - Before Continue, the work file held 3 passed checks.
  - After Home → Continue → Hand in, the hand-in has `"checks": []`.
  - The Teacher view shows **Checks: none** (`#113`) for a project that passed (`#79`).
- Cause:
  - `restore_work` (`crates/bionet-app/src/handin.rs:360`) jumps with `debug_mark_done_until(at)` and restores answers, but no step reports.
  - `current_work` (`handin.rs:174`) builds `checks` only from `st.report`.
- Who it hurts: every student who finishes over two sessions. To the teacher their passed project looks unverified.
- Fix:
  - In `restore_work`, keep `w.checks`, e.g. `self.home.restored_checks = Some((w.lesson.clone(), w.checks.clone()))`.
  - In `current_work`, for each step whose `report` is `None`, append the restored lines whose `step` equals that step's title.
  - Clear them when that step reports again.
  - Test: pass the build → Home → Continue → `hand_in` → the 3 passed checks are present.
- Lane: **home** (handin.rs).

**M2. Re-opening a finished project wipes the saved work. A second "Hand in my work" then overwrites the good hand-in with a blank one.** Home, size S–M.
- Evidence:
  - After Finish, the project card on Home offers "Open" next to "Hand in my work" (`#96`).
  - Open starts at step 1 with a blank canvas (`#97`, `#100`).
  - Typing one word into step 2 rewrote `.work/project_open.handin.json` with 4 empty answers and `finished: false`.
  - "Hand in my work" on Home then overwrote `Hand-ins/2026-11-27-me-project_open.handin.json` with that blank work: no pick, `checks: []` (`#99`).
  - "Do it again" on the end card also starts blank (`#94`).
- Cause:
  - `home/mod.rs:273`: `restore_work = (!done && …)`. A finished lesson is never restored, but its snapshot is still written on the first edit (`handin.rs` `tick`).
  - `write_handin` (`handin.rs:245`) uses a name that depends only on date, student and lesson, and overwrites without asking.
- Who it hurts: the student who opens the finished project to show a friend or a teacher, then hands in again because the teacher asks. The real work is gone.
- Fix:
  - **Open on a finished project:** restore the saved work. Drop `!done`, or restore at the end card.
  - **Do it again:** first copy the work file to `project_open-<yyyymmdd-hhmm>.handin.json` in `.work`, then start blank.
  - **`write_handin`:** if the target exists, write `…-2.handin.json`, `-3`, … rather than overwrite. Or put the time in the name.
  - Test: finish, hand in, Open, type, hand in again → the first file is unchanged and a second file exists.
- Lane: **home**.

**M3. Half of Explore's "Start here" examples fail on the engine students actually run, with raw red engine errors.** Home and shell, size S.
- Evidence:
  - Explore → "Neurons that get tired" (Easy, third card) → Run.
  - Three red toasts: "The engine reported a problem: component bionet.lif_curr is not supported by the reference engine (code build_failed)" and two "unknown population p1/p2 (code probe_failed)" (`#126`).
  - The What to watch on the same screen says "b_a", "tau_a", "Probe a to watch".
- Cause:
  - For learners the app falls back to the built-in engine for good when Julia isn't ready within 8 s (`app.rs:1538`, `FALLBACK_OFFER_S = 8.0`), which it never is cold.
  - `explore_sections` (`home/view.rs:834`) puts every non-`book_` example under "Start here".
  - Using `bionet_lesson::REF_BUILTINS` as the test, 9 of the 19 fail: adex_patterns, burst_vs_regular, hh_action_potential, integrator_types, izhikevich_zoo, rate_memory, resonance, spike_frequency_adaptation, synapse_shapes (and their `lif_curr`, `hh`, `qif`, `rate_unit`, … parts).
- Who it hurts: the curious student who follows the Home link "Look at examples". Many students go there first.
- Fix:
  - In `explore_sections`, when the engine is `bionet-ref`, move examples whose components are not all in `REF_BUILTINS` into a third section, "Needs the full engine", with Open disabled and a one-line reason. Or switch to Julia, if it is ready, when one of these opens.
  - For learners, map `build_failed`/`probe_failed` to one plain toast: "This example needs the full engine, which isn't running."
  - Test: with the ref engine, every "Start here" card builds and runs with no error toast.
- Lane: **home** (Explore), **shell** (toast).

Nothing else blocks a class. No crash, no other data loss and no dead-end lesson was found in what I played.

## 6. Later (ranked)

1. **L1. The Coach contradicts the design check.**
   - Evidence: in a coincidence build, the Coach's one-click "Give it a steady push (300 pA)" takes the accent before linking (`#69`), and again after a quiet run (`#59`, `#74`). That push makes the check fail ("also fires when no two inputs arrive together", `#105`).
   - Fix: in the project and on the bench, offer "no input" or "has not fired" only for neurons with no incoming links. For a neuron fed only by timed inputs, say "Make its links stronger" instead (canvas `problems::nothing_drives`, Coach). Size S.
2. **L2. Adding a link silently weakens the existing default links.**
   - Evidence: 15 → 10 nS when the third input was linked (`#72`, `#73`). A passing circuit breaks with no word.
   - Fix: freeze a link's strength once a run has used it, or toast "Shared the push: each link to Neuron 1 is now 10 nS (was 15)". Canvas `defaults.rs`. Size S.
3. **L3. The project's "Test a prediction" step uses the old free-running Restart.**
   - Evidence: `#88`.
   - Fix: use the bench test run ("Restart (4 s)", stops, whole run in view) in free-build lesson steps too. Shell `testrun.rs`. Size S.
4. **L4. The bench refits after each drop, so parts move between gestures.**
   - Evidence: my next link drag hit empty space (`#106`). A part dropped on a wire hides the wire (`#107`).
   - Fix: refit only when a part would be off-screen. Nudge drops off existing wires. Canvas. Size S.
5. **L5. Card clipping.**
   - Evidence: at 1440, the project build card's "About this lesson" and "Not yet" banner are under the pinned block (`#71`, `#74`). At 900x600, 2.1's verdict and explanation are hidden, and the evidence is on the hidden Voltage tab (`#123`).
   - Fix: give the scroll area a bottom inset equal to the pinned height; on guess steps, open the Scope on Voltage. Shell. Size S.
6. **L6. Counts disagree.**
   - Evidence: Home "1 of 6" vs Teacher "1/5 · challenges 0/3"; "Path 1/27" ignores the finished project (`#61`, `#96`, `#110`).
   - Fix: use one counting function for both, and count the project. Home. Size S.
7. **L7. Words.**
   - The project's key words "spike · threshold" (`#80`) should be "firing line".
   - The link chip offers Learn before Stage 5 (`#31`, `#120`).
   - The chip stays open into the next step.
   - "Just watch: there is nothing to change here." (DN13, `#33`, `#116`).
   - Explore's What to watch uses parameter names ("b_a", "tau_a").
   - "0.7 nS" and "−64.6 mV" decimals.
   - The rate badge truncates part names ("One spik", `#58`).
   - Breadcrumbs "My network: My network 2" and "My network: Me: Your own network" (`#46`, `#114`).
   - Content, canvas, shell. Size S.
8. **L8. 1.1 "Make it yours": "Not yet… change something, and run again" shows while the run is live.**
   - Evidence: `#15`.
   - Fix: say "Turn the dial until the goal ticks." Content. Size S.
9. **L9. Learners never get Julia.**
   - The 8 s fallback is permanent, so the Textbook track's full-engine lessons open as reading.
   - Fix: once Julia finishes warming up, switch to it for Explore and Textbook items (not mid-lesson). Shell. Size M.

## 7. Good now: must not regress

- **First spike:** live in 2 clicks with no modal, and the goal ticks as you turn the dial (`#03`).
- **Predict → observe:** guess steps can't be spoiled (`#05`, `#120`), and a wrong guess gets a kind reply that says what to look at (`#122`).
- **Seeing:**
  - Voltage lanes per neuron, with the small bump zoomed in (`#118`, `#122`).
  - The bench's "Restart (2 s)" test run from 0 (`#57`).
  - Rate badges on the bench (`#50`).
  - A glow, not a strobe (`#15`).
- **Building:**
  - ghosts and link-on-body in 1.2, 1.3 and 2.1 (`#19`, `#29`, `#120`);
  - take-turns from shelf defaults, with the Coach naming lockstep and fixing it in one click (`#50`–`#52`);
  - coincidence from plain search (`#53`–`#59`).
- **The capstone:**
  - Plan it with a behaviour pick;
  - checks specific to that behaviour, with reasons a student can act on (`#71`, `#74`, `#105`);
  - answers, draft, layout and pick survive Home → Continue with the file unchanged (`#84`);
  - the hand-in keeps the passing design separate from the post-test circuit;
  - the Teacher view shows Picked, all answers and the student's own layout (`#113`, `#114`).
- **Zero learner dialogs** across everything above.
