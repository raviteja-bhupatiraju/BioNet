# Content lane log

Branch `content`, worktree `dn1:~/code/BioNet-rd-content`. Merged `engine`, `home` and `main` (last: after the Stage 5 lessons).

## Done
- **Path lessons** (`tutorial/path/**`, all on the built-in engine, all with a passing reference playthrough):
  - Stage 1 Spark: p1_1_make_it_fire, p1_2_louder_means_faster (build: neuron B), p1_3_random_rain (build: Random spikes + link), p1_4_leaky_bucket, p1_5_speed_limit; challenges c1_metronome, c1_exactly_five, c1_late_bloomer (build: the neuron).
  - Stage 2 Connect: p2_1_message_across_the_gap (build link), p2_2_strength_in_numbers (build link), p2_3_excite_or_inhibit, p2_4_timing_is_everything, p2_5_dominoes (build link); challenges c2_domino_4, c2_doorbell, c2_louder_goes_first (free build + solution network).
  - Stage 3: p3_1_knee_jerk (build the inhibitory middle neuron), p3_2_runaway, p3_3_brakes_keep_it_calm (build the brakes), p3_4_beat_from_a_pair (adaptive_lif, build both Inhibit links); challenges c3_calm_the_crowd, c3_walker (blank bench, pop_any + count_pops + has_proj), c3_veto, c3_knee_jerk, c3_under_pressure.
  - Stage 4: p4_1_referee (build referee + 3 Inhibit links), p4_2_close_race, p4_3_memory (build the loop), p4_4_on_off_switch (build the eraser); challenges c4_referee, c4_underdog, c4_light_switch.
  - Stage 5: p5_1_fire_together, p5_2_before_or_after, p5_3_finding_the_pattern, p5_4_teach_a_reflex (Pavlov); challenge c5_pavlov.
  - project_open: blank-bench free build (checks: two linked Neurons, something fires) + design sheet as reflections; rubric and starting points in `deeper.md`.
  - Every lesson: labels (Push/Size/Rain/Strength/...), `say` on every check, `under_the_hood` on the explain step, <= 250 card words, no equations or code names on the card.
- **Tests** `crates/bionet-tutorial-check/tests/suite/path.rs`: parse + validate on built-ins; playthrough per stage (`path_s1_pass_on_ref` .. `path_project_passes_on_ref`, seeds 1..seed_count for random input); pins; card fit + writing lint (incl. say and under_the_hood); negative control (every challenge fails when the learner does nothing, free-build steps on the bare lesson network); `path.json` vs folders (both directions). `path_probe` (ignored) = calibration aid.
- `tutorial/path.json`: titles fixed, p2_3 renamed "Excite or inhibit" (D7: "push" already means the current), unbuilt entries removed (see Left), challenge goals match the lessons.
- `tutorial/glossary.json`: 21 new terms (push, leak, Learn link, coincidence detector, synfire chain, volley, reflex, interneuron, runaway excitation, Tiring neuron, burst, half-centre oscillator, central pattern generator, winner-take-all, working memory, bistable, conditioning, unsupervised learning, Random spikes, Steady beat, One spike) and 8 aliases (firing line, rest after a spike, spikes per second, all or none, balance, Excite link, Inhibit link/brake, fire together wire together).
- `docs/guide/student-guide.md`, `teacher-guide.md` rewritten (six-period plan, stage outcomes, project rubric, teacher view, Textbook track, setup appendix); `docs/html/*` re-rendered with pandoc.

## Outside my files (small, in commit messages)
- `bionet-tutorial-check/src/run_ref.rs`: playthrough uses `playthrough_plan`; free-build challenges need no solution.
- `tests/suite/structure.rs`: `manifest_consistent` skips `tutorial/path`.

## Decisions / calibration notes
- Lessons build elements in later steps; the reference playthrough runs the full lesson network in every step, so earlier steps neutralise those elements with `setup`/`proj_setup` (rate 0, weight 0). Harmless in the app (missing elements are skipped). Engine lane: dropping later-built elements from `playthrough_network` would make this unnecessary.
- The built-in engine cannot record synapse weights, so Stage 5 checks learning by behaviour (after training, the cue alone fires the listener), never by a weight probe.
- 1.3 rain 0.0125/ms (step 0.0005) gives 21.7-23.7 Hz; 3.2/3.3/c3 E-I crowd = lab 04_balance (brakes 4 nS: 9.5 Hz, cv 0.63; off: 143 Hz); 3.3 tune band 15-30 at 3 nS; c3_under_pressure input 0.03 (21 Hz at 4 nS, 6.8 at 6); knee-jerk brake 25 nS tau 10; half-centre pair i_e 400/380, b_a 30, tau_a 300, Inhibit 20 nS tau 10; memory loop FixedInDegree 10, tau 80 ms, 0.16 nS (bistable from 0.15; the on state is fast, ~135 Hz, said honestly in Under the hood); eraser threshold ~3 nS; WTA = lab 06; Pavlov a_plus 0.2 (10 Hz bell, 20 pairings), 0.8 for 5 pairings; 5.3 together 5 regular + 15 Poisson, a_minus = 2 a_plus.
- c1 Late bloomer window 80-120 ms (95-105 is a 0.6 pA window).

## Left
- Not written (removed from `path.json`): 1.2b A real spike up close (needs Julia HH), 3.5 Neuron personalities (Izhikevich, Julia), c3_heartbeat, c4_attention_gate, c4_count_to_two, c4_fast_drummer, c5_pattern_detective.
- Not verified in the running app by me (headless shot / drive) beyond what the other lanes report; the app runtime for build/free-build is the engine lane's.
- Teacher's wished class-CSV columns (`challenge_id, solved, attempts, hints, shown, explain_text`) are not implemented by any lane; the guide does not promise them.
