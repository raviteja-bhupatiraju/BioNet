# Critic response to Designer and Teacher, review round 1

Read: `designer.md`, `teacher.md`, `fix-round-1.md`. I did not drive the app again.

## 1. Where I disagree

1. **T1 versus D9 (the nine guess steps). Pick D9's reorder, not T1's "Locked in, find out next card".**
   - Teacher's fix (T1) sets `observe: []` and moves the verdict to the next card. The observation then arrives a card later, and an engine change has to carry the verdict across steps.
   - Designer's reorder (D9) puts the build card first, then the guess, then the run: "Draw the link → what will the listener do? → Run to see". The guess stays a real prediction, the result shows in the same card, and the change is content-only.
   - So: use the reorder wherever the guess does not depend on the student's own build choices. Use T1's deferral only where reordering would give the answer away. Today 3.1 (`predict_relax`) is the only such case.
   - `fix-round-1.md` assigns both to fix-words without choosing. Choose now, or the nine lessons will come back mixed.
2. **D8: "drop the measured value in path lessons". Keep it on failures, in words.**
   - A student who fails a challenge needs the number to steer. Example: "Not yet: End fired 140 times; it needs 150" (T7).
   - Drop the decimals and machine units, not the information.
   - On a pass, the value can go.
3. **D2.4: automatic 1/10× replay of every capture of 200 ms or less. Make it an opt-in "▶ Watch it slowly" button, or a per-step lesson flag.**
   - Forcing it on every short check makes each retry in a tuning challenge (Late bloomer, Doorbell) about 2 s slower. Students will then stop experimenting.
4. **D2.2: automatic y-zoom when a trace moves less than 3 mV.** Agree, but only with the firing line or an "×10 zoomed" tag always on screen. Otherwise a 0.8 mV bump looks like a near-spike, which teaches the wrong size.
5. **T10: silence the Coach's firing problems inside lessons. Silence them only for pinned lesson parts.**
   - In free-build challenges and the project, the Coach is the only help a student alone has.
   - Muting it there brings back my round-0 complaint: "fails silently".
6. **D1: start free running automatically on entering a live step.** Agree, with two guards:
   - It must stop when the student leaves the step.
   - It must never start on a prediction step, or the answer is shown before the guess (the 1.1 spoiler again).

## 2. What all three of us missed or under-tested

- **Fan-in is not recomputed.** When a second link joins a target, the first link keeps its fan-in-1 strength (25 nS). So every two-input design (Doorbell, coincidence, referee builds) starts with each input firing the target alone (critic `#70`). This is a **defaults** bug, not "feedback". `fix-round-1.md` files it under fix-live as F19. It belongs to **fix-build** (`defaults.rs`/`add_link`).
- **The Julia/built-in split in `snap.rs:17`.** Whatever F1 does must keep the Julia engine's pairing correct when Lab tools switches to the full engine. Otherwise we fix the built-in path and break the Textbook track. Key the rule on the engine that will run the network, and test both.
- **Untested by all three:**
  - The Explore → example → Remix → My networks round trip in learner mode.
  - An autosaved network coming back after quitting the app.
  - Undo after a ghost has snapped.
  - Space or Delete typed inside an Explain text box: does it run or delete on the canvas?
  - The Textbook track banner "56 of 78 lessons open in reading mode" on our runs. Someone must confirm whether that comes from the dn1 environment or happens on a default install. If it happens on a default install, the Textbook track is mostly unusable, and nobody owns it.
- **Project `max_pops: 20` and the free-build `allow` lists.** No one checked what the student sees on hitting a limit, or when they try a Steady beat part where it is not allowed. Each should give a plain message, never a silent refusal. Today the refusal is a generic toast.
- **Stage 5 has one challenge and the project check is trivial.** The Teacher flagged this; I agree. A capstone that says "Your circuit runs" to anything does not pass acceptance test 12's "app verifies the behaviour". At minimum, the project should let the student pick one behaviour check from a menu (fires, alternates, one wins, remembers, learns) using the existing structure and metric conditions.

## 3. Assignments in `fix-round-1.md` that are wrong or under-specified

| Item | Problem | Make it |
|---|---|---|
| F1 (fix-build) | "Snap synapse to what the lesson allows" alone leaves the free bench on `exp_curr`, which gives the −3600 pA brake and −120 mV (F8). | On the built-in engine, links into `adaptive_lif` use `exp_cond` (Inhibit `e_rev −80`) everywhere, in lessons and on the bench. Keep the Julia pairing behind the engine check. |
| E2E take-turns test (fix-build) | Under-specified. | It must also (a) grade c3_walker as passed and (b) grade project_open as passed with a Tiring-neuron pair. Both builds go through the canvas `add_link` path, starting from Coach-default pushes, with a Coach line if they lock step. |
| F19 (fix-live) | Mis-filed. | Fan-in recompute → fix-build. The feedback wording stays with fix-live or fix-words. |
| T1 + F6 + D9 (fix-words) | Two incompatible fixes. T1's deferred verdict needs `lesson/panel.rs` engine code, which is not a words lane's job. | Decide reorder-first (see §1.1). Name an owner for any panel change. |
| F7 (fix-live) | "Re-run from 0" does not cover the broken Rewind. | Also: Rewind to t shows the window around t, or the scrubber stops at the start of the history buffer. Restart sits in the learner bench bar, with no dialog. |
| F12 (fix-visual) | Restoring challenge work touches the lesson runtime, not visuals. | Fine to keep in fix-visual, but it needs engine sign-off, since snapped and pinned parts must restore correctly. Test: leave Walker mid-build, Continue, and the parts are still there. |
| F13 + T12 (fix-visual) | Two rules. | One rule: resume the lesson in progress at its step; else open the first not-done path lesson; never a challenge that was only opened. |

## 4. Top 5 must-pass checks for review round 2

Fresh profile, real app, 1440x900 and 1180x800.

1. **Take turns is designable.**
   - Walker from an empty bench, shelf and Coach only: alternation passes the graded check in ≤ 10 min.
   - The same pair in the Open project passes its check.
   - Zero red engine toasts, voltage never below −85 mV.
2. **Lesson 1.1 is live.** After Start, turning the Push dial makes the cell fire within 1 s without pressing Run, the goal ticks in place, and step 2's plot is empty until "Run to see".
3. **Build steps never lose the student.**
   - In 1.2, 1.3 and 2.1, the ghost is fully on screen when the step opens, and the dropped part stays on screen.
   - Dropping a link on the target's body connects.
   - The accent is never on a control that does nothing.
   - The step's goals and result stay visible next to the shelf, at 1180 too.
4. **Screen and card agree, in words.**
   - In every guess step of Stages 1–4, the text after the run describes what the run showed. A scripted check flags any explanation that claims activity while the observed value is rest or 0 Hz.
   - A scripted scan of rendered strings in lessons 1.1–2.5 finds no `e-`, no `.00`, no `_` ids and no "Your neuron".
5. **Coincidence from a blank bench, learner mode.**
   - Two One spikes plus a Neuron.
   - Restart from 0 with no dialog.
   - Within 10 min, the neuron fires for the together case and stays quiet at 40 ms apart (default strengths fan-in-corrected).
   - Or, if T11's rebuilt 2.4 ships, its build and challenge pass the same way.
