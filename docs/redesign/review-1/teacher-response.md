# Teacher response to the round-1 reviews and the fix assignments

I read `critic.md`, `designer.md` and `fix-round-1.md`. I agree with almost all of the Critic's and Designer's findings. F1 (Walker and the project can't link into a Tiring neuron) is the most damaging finding of the round; I missed it because I didn't reach Stage 3 in the app. Below are only the disagreements, the gaps, the assignment problems, and the checks for round 2.

## 1. Where I disagree, and why

1. **The nine guess-before-build steps (F6, D9, T1): reorder them; my "Locked in" texts are only the fallback.** D9's fix for 2.1 (build first, then guess, then run) is better than my deferral, and it needs no engine change. The guess's own Run becomes the real observation, and predict, observe and explain stay on one card.
   - The pattern already exists in 1.2 `add_b`: a `narrative` step with `build`, then the guess. Apply it to all nine (1.3, 2.1, 2.5, 3.1, 3.3, 3.4, 4.1, 4.3, 4.4).
   - New order: a build step (narrative, no check) → the guess (its `observe` now runs the built circuit) → the "see" checkpoint → explain.
   - Reword each guess prompt from "If you add X…" to "You added X. When you press Run, what will…?"
   - Use my "Locked in. … on the next card" texts only where reordering is impossible.
2. **D8, "prediction results say 'Here's what happened:' in every case": no.** D3 retired *scores*, not *feedback*. Telling a student their guess was wrong, together with the `option_why` line ("Flat would mean nothing builds up…"), is the most effective teaching on the card; the Critic rated it PASS for the same reason. Keep the verdict and keep it free; remove only the green ✓ next to "measured" (T14).
3. **D8, "never a red ✗": agreed for goals not yet attempted.** After a run, a failed goal still needs a visible marker. Use amber ○ plus the condition's `say` and a direction ("Not yet: 0 spikes a second. Try a bigger push."). That is fine.
4. **F19, "recompute fan-in strength for existing links when a second link joins": only for links still at their default strength, and say so on the link chip.** Silently changing a strength the student set destroys their experiment and teaches that the tool is unpredictable.
5. **D2.4, replay short captures at 1/10× by default: yes, but only in Stages 1–2 and only for runs ≤ 200 ms.** Make it skippable on the first click. A 2-second wait on every run of a 30-run period adds up.

## 2. What all three of us missed

- **Nobody played Stages 3–5 in the app.** The Critic tried only the Walker challenge; I only read the JSON. Every Stage 3–5 build step (middle neuron, brake group, referee, loop, eraser) and every Stage 4–5 challenge is unverified on the canvas. F1 suggests more of the same is waiting there.
- **Classroom logistics.**
  - The Class tab sees only the profiles on the teacher's own computer.
  - Hand-ins must be collected per computer by hand.
  - The lessons' "In your own words" answers, the exit tickets the teacher guide recommends, never reach the teacher; hand-ins cover only challenges and the project.
  - A configurable hand-in folder (for example a shared drive, set in Class settings) and lesson reflections in the progress export would make this teachable at 30 seats.
- **Colour-blind students.** Excite (green) and Inhibit (pink) differ mainly by colour, and about 8 % of boys can't tell them apart. The inhibit end bar ─┤ must be clearly visible at lesson zoom (D11 touches this), and the chip/Details switch must carry the words, not only the colour.
- **Show the answer in challenges** gives the student the circuit before they have tried twice. Gate it behind the hint ladder: it unlocks after the last hint, as it already does on build steps.
- **Stage 5 has one challenge.** Learning circuits get the least design practice right before the project (my §4).

## 3. Assignments that are wrong or under-specified

- **T11 (One spike, Steady beat): fold them into existing lessons; add no new lesson.** The stages already run over 45 minutes.
  - **2.4 Timing is everything.** Replace the senders with two **One spike** parts the student drops onto ghosts, and link each to the detector. The control becomes B's **When** (label `"When", unit "ms"`). Challenge: "Set B's When so it fires as late as possible after A, while the detector still fires." This also removes the "B's push (smaller is later)" hack.
  - **2.5 Dominoes.** The pacemaker becomes a **Steady beat** the student drops onto a ghost (the group-to-group links stay).
  - **Doorbell.** Optionally make the buttons One spike parts.
  - Each change needs recalibration and a passing playthrough in `path.rs`.
  - Owner: fix-words, since it is content; it needs engine help only if `single_spike` lacks a lesson-controllable `t`.
- **T1 / F6 / D9 (fix-words).** Point the lane at §1.1 above (reorder), not at my "Locked in" texts.
- **F3 (capstone counts Tiring neurons) needs an engine change** (`component_any` matcher in `bionet-lesson`), but it is listed under fix-build with no engine owner. Name who changes `structure.rs`. Apply the same matcher to Walker and Calm the crowd.
- **Two lanes edit the same result-line code.** T14 (fix-live) and D8/F9 (fix-words) both rewrite the result lines in `lesson/panel.rs` (around lines 480 and 617–700). Give one lane the whole result block, or they will conflict.
- **F19 (fix-live) and T7 (fix-build) are the same problem:** default link strength for groups and the second input. Put both in fix-build with the calibration tests.
- **T5 sits in fix-visual but is runtime logic** (control overrides not written into the hand-in network). Spell it out: save the network with the control values of the last passing graded run, and store `say` in `CheckLine.text`.
- **Add to every lane:** play one Stage 3–5 lesson that touches your area, end to end, in the real app.

## 4. My top 5 must-pass checks for review round 2

1. **Walker from an empty bench, through the canvas.** Two Tiring neurons and two Inhibit links with shelf defaults take turns, and the check passes in ≤ 10 minutes with no red toasts. The same circuit passes the Open project's check.
2. **Guesses match the screen.** In 1.3, 2.1, 3.3 and 4.3 the guess's Run shows the behaviour the explanation describes (rain scatters, the bump appears, the crowd calms, the loop holds), and the Scope is cleared when the guess card opens.
3. **Every build step is doable without hunting.** Check 1.2, 1.3, 2.1, 3.1, 4.1, Domino 4 and Calm the crowd at 1440×900 and 1180×800:
   - the ghost is in view on entry, with no zoom;
   - a link dropped on the neuron's body connects;
   - the goals, the Run button and the feedback are visible without scrolling the card.
4. **Lesson 1.1 is live.** Turning the dial, without pressing Run, makes the cell flash within 2 s. "Make it yours" ticks live and only while the setting holds for the whole window.
5. **The teacher round trip works.** A student solves Metronome, Domino 4 and the project and hands them in. In Hand-ins the teacher sees plain-language checks and the student's explanation. **Open the network** runs the student's actual solution (Metronome ticks 45–55 times a second). Home → Continue reopens a half-done lesson at the right step.
