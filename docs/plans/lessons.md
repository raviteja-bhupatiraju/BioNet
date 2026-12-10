# Plan: lane `lessons` (beginner lessons 02-06), revision 1

Audience: the coordinator and the `learn` lane. Status: executed; every number below was
measured on bionet-ref (BNSS-1) and is pinned in `crates/bionet-lessons-check`.

## 0. Scope and ownership
- Owned: `lessons/02_synapses/` .. `lessons/06_wta/` (each `lesson.json` + `extras.json`),
  `crates/bionet-lessons-check/**` (new test-only crate), this file, `docs/NEEDS.md` (appended).
- Not touched: `crates/bionet-lesson`, `crates/bionet-app`, `lessons/00_*`, `lessons/01_lif`,
  `components/`, `examples/`.
- Format: schema 1 exactly as merged in main. Main's `bionet-lesson` has `deny_unknown_fields`
  and none of the learn-lane fields (learn.md section 5), so the lessons do not use them. The
  intended `recap`, `quiz`, `layout` and per-step `solution` live in `lessons/NN_x/extras.json`
  for the learn lane to fold in once the fields exist (shape: section 6).

## 1. Constraints that shaped the lessons (found in the merged code)
1. Only population parameters can be changed by `setup` or by the learner
   (`Lesson::network_for_step` only edits `PopSpec.params`). Projection parameters (weight, e_rev,
   tau_syn, STDP rates) are fixed per lesson. Knobs used: LIF `i_e`, `v_rest`, `v_th`; Poisson
   `rate`. "Switch a population off" = `v_th = 20 mV` (unreachable: excitatory e_rev is 0 mV).
2. Probes and `v_max` work on population states only (L405 checks pops), so synaptic weights
   cannot be observed. Lesson 05 reads learning from spike times instead.
3. Metrics: `mean_rate`, `spike_count`, `isi_cv`, `first_spike_time`, `v_max`. There is no
   minimum, mean voltage or ratio metric. An IPSP is measured as `v_max` over a short window
   around its trough (a dip shows as a maximum below rest); "no dip" as `v_max = -80` after
   arrival in a cell that starts at -80.
4. Every run restarts from the base network: no learning carries over between steps and there
   is no parameter schedule inside a run, so each lesson's story fits inside single runs.
5. bionet-ref runs only the four builtins (`bionet.lif`, `bionet.poisson`, `bionet.exp_cond`,
   `bionet.exp_cond_stdp`). All five lessons use builtins only, so bionet-ref and the Julia
   engine agree bit for bit and deterministic checkpoints can be exact.
6. Poisson streams are keyed by seed and pop id; the app's engine may use other pop ids
   (learn.md section 6), so every condition that depends on Poisson input is a band that holds
   for seeds 1..=20 (checked by `explore_lessons`; the suite rechecks 12, 6 and 12 seeds).

## 2. Curriculum (each lesson attacks one misconception)
| Lesson | Misconception | Network | Poisson? |
|---|---|---|---|
| 02_synapses | One spike from a neighbour makes a neuron fire. | 4 LIF pops, 3 `exp_cond` projections | no (exact) |
| 03_noise | Below-threshold average input never fires; firing is clock-like. | Poisson 200 -> LIF 20; LIF twin | yes (bands) |
| 04_balance | Inhibition is a small brake; without it, a bit more firing. | Brunel-style 400 E / 100 I / 400 ext | yes (bands) |
| 05_stdp | A synapse gets stronger just because it is used a lot. | teacher, early/late helpers, 2 students | no (exact) |
| 06_wta | Small input differences stay small at the output. | 3 choice groups + shared inhibitors | yes (bands) |

Arc: one synapse (02) -> many random synapses (03) -> a recurrent E/I network (04) -> synapses
that change (05) -> a circuit that computes (06). Each lesson recalls the previous one (rheobase
in 02/03, wobbles in 04, the v_th = 20 trick in 06).

Writing level: about 12 years old. Short sentences (lint: mean <= 12.5 words, none > 30, over
all learner-facing text; measured 9.7-11.3), warm tone, one idea per step, prediction before
every observation, the misconception block written for teachers (with honesty caveats).

## 3. Lesson by lesson (steps, checkpoints, where each number comes from)
Common: dt 0.1 ms, LIF defaults tau_m 20 ms, c_m 250 pF, v_rest -65, v_reset -70, v_th -50 mV,
t_ref 2 ms (R = 0.08 mV/pA, rheobase 187.5 pA); excitatory `exp_cond` e_rev 0, tau_syn 5 ms.
"Exact" = deterministic, pinned to 1e-4 in `lessons_pinned_values`; tolerances in the lesson
are 0.02 mV / 0.3 ms. "Band" = Poisson-dependent; ranges are min..max over seeds 1..=20.

### 3.1 Lesson 02: synapses and PSPs (run 60 ms)
Network: `sender` (1, i_e 250 pA: first spike 27.8 ms, next at 62 ms, outside the run),
`crowd` (25), `blocker` (25), `listener` (1). All-to-all, weight 1 nS, delay 1 ms; blocker's
synapse e_rev -80 mV. A pop with i_e 250 fires all its neurons at 27.8 ms (identical cells).
| Step | Kind | What is checked (value, origin) |
|---|---|---|
| intro | narrative | gate, weight, delay |
| predict_one | prediction (choice) | "rises < 1 mV" |
| one_spike | checkpoint | v_max [0, 28.75) = -65 (no input before arrival at 28.8 ms); v_max [28.75, 60) = -64.179 (exact; theory 0.82 mV peak: 1 nS x 65 mV x 5 ms / 250 pF x 0.63); 0 spikes; sender t1 27.8 |
| predict_crowd | prediction (numeric 20 +/- 3) | naive 15 / 0.8 ~ 19; true threshold count 21-25 (20 senders peak at -50.17, 26 fire) |
| crowd | manipulation crowd.i_e = 250 | listener fires at 32.9 ms (exact); crowd 25 spikes |
| inhibition | narrative | battery idea; weights never negative |
| predict_block | prediction (choice) | "dips a few mV" |
| block | checkpoint | v_max [28.75, 60) < -65 (-65.150); v_max [35, 42) = -68.677 (trough -68.96, exact) |
| tug_of_war | checkpoint | sender + crowd + blocker: 0 spikes, peak -53.358 (exact) |
| predict_battery | prediction (choice) | "nothing" |
| battery | manipulation listener.v_rest = -80 | v_max [30, 60) = -80.000 (driving force 0); blocker 25 spikes |
| excited | manipulation v_rest = -55 | v_max [35, 42) = -61.129 (dip ~6 mV vs 4 at -65; exact) |
| goalkeeper | challenge blocker.i_e (setup 200) | listener silent. Sweep: 200, 220, 230 fire (blocker t1 55.5, -, 32.6 ms, too late); 240, 245, 250..1000 silent (t1 30.4 ms at 240) |
| reflect | reflection | |

### 3.2 Lesson 03: Poisson input and irregular firing (run 2000 ms)
Network: `noise` Poisson 200 at 0.01/ms -> `cells` LIF 20, FixedInDegree 31, 2 nS; `twin` LIF 1
with i_e 170 pA (estimate of the mean synaptic current: 31 x 0.01/ms x 2 nS x 5 ms = 3.1 nS at
about -55 mV -> ~170 pA; below rheobase). K/w chosen from a sweep ((25, 2.5), (31, 2), (40, 1.5),
(50, 1.25)) for ~10 Hz with clear fluctuation-driven firing.
| Step | Kind | Checked (band over 20 seeds; seed 1) |
|---|---|---|
| intro | narrative | Poisson rain, rate units 1/ms |
| predict_lockstep | prediction | observes cells rate and CV |
| storm | checkpoint | noise rate [9, 11] (9.62-10.50); cells rate [6, 16] (8.69-11.92; 9.36); cells CV [0.5, 0.85] (0.643-0.757); cells v_max [-51, -49.5] (reaches threshold) |
| predict_twin | prediction | "never fires" |
| twin | checkpoint | twin 0 spikes; twin v_max [1000, 2000) = -51.4 (exact, -65 + 170 x 0.08); cells rate >= 5 |
| clock | manipulation twin.i_e = 250 | twin CV <= 0.05 (0); twin rate 29.2 +/- 1 (28.89 exact: ISI 34.2 ms); cells CV >= 0.5 |
| predict_double | prediction | "more than three times" |
| double_rain | manipulation noise.rate = 0.02 | noise [19, 21]; cells [35, 60] (43.1-47.7); CV [0.25, 0.5] (0.360-0.414) |
| tune_rain | challenge noise.rate | cells [20, 30]. Sweep (6 seeds): 0.012 -> 16-19, 0.013 -> 19-23, 0.014 -> 22.7-26.6 (solution), 0.015 -> 26.6-30, 0.016 -> 30-34 |
| reflect | reflection | |

### 3.3 Lesson 04: E/I balance (run 1000 ms)
Network: the content lane's `brunel_ei_balance` (Brunel 2000 style): external Poisson 400 at
0.02/ms; exc 400, inh 100; FixedInDegree 40 ext (1 nS), 40 E (0.5 nS), 10 I (4 nS, tau 10 ms,
e_rev -80), delays 1.5 ms. Same as the example's numbers (exc ~10.7 Hz there, seed 2000).
| Step | Kind | Checked (band over 20 seeds; seed 1) |
|---|---|---|
| intro | narrative | 4:1 mix, danger of E->E |
| predict_calm | prediction | observes exc rate and CV |
| balanced | checkpoint | ext [19, 21]; exc [6, 14] (9.34-11.07; 9.73); inh [6, 14] (9.69-10.98); exc CV [0.45, 0.8] (0.587-0.641) |
| predict_brakes | prediction | "more than ten times" |
| no_brakes | manipulation inh.v_th = 20 | inh 0 spikes; exc rate >= 100 (142.1-145.3); exc CV <= 0.15 (0.052-0.056) |
| balance | narrative | tug of war explanation |
| tune_drive | challenge external.rate | exc [13, 19] and CV >= 0.45. Sweep: 0.015 -> 3.7-4.7, 0.024 -> 14.1-15.8, 0.025 -> 15.0-16.9 (solution), 0.026 -> 16.5-18.4, 0.03 -> 21.0-21.3 |
| reflect | reflection | |

### 3.4 Lesson 05: STDP (run 3000 ms; deterministic)
Network: `teacher` (1, i_e 212.5: v_inf -48 mV, period 50 ms, t1 42.9 ms); `early` (10,
v_rest -62, i_e 175) and `late` (10, v_rest -73.4, i_e 317.5) have the same v_inf -48 mV and so
the same period, but start closer/further from threshold: t1 39.0 ms (4 ms before the teacher)
and ~50.8 ms (8 ms after). `student_a`, `student_b` (i_e 100, rest -57). teacher -> students
`exp_cond` 20 nS; early -> A and late -> B `exp_cond_stdp`, w0 0.3 nS, a_plus 0.05, a_minus
0.06, tau 20/20 ms, w in [0, 3]. Chosen from a sweep of w0 (0.3, 0.5), a_plus (0.03, 0.05) and
teacher weight (10, 20): with 10 nS the late cue began to drive B; with a_plus 0.03 A learned
only partly in 3 s.
| Step | Kind | Checked (all exact) |
|---|---|---|
| intro, rule | narrative | cast; before -> stronger, after -> weaker |
| predict_who | prediction | "only the early helpers" |
| learn | checkpoint | teacher t1 [0, 50) 42.9; A t1 [0, 50) 45.5 (after teacher); teacher t1 [2500, 2550) 2542.9; A t1 2541.3 (1.6 ms before the teacher); B t1 2545.9 (after); A 20 spikes in [2500, 3000) (fires on cue and teacher); B 10. Explore aid: final w early->A 3.0 (w_max), late->B 0.0057 |
| predict_no_teacher | prediction | "A never fires, no learning" |
| no_teacher | manipulation teacher.i_e = 0 | teacher 0; early 600 spikes; A 0; B 0 (weights stay 0.3: no post spike, LTD needs y_post > 0) |
| reflect | reflection | |

### 3.5 Lesson 06: winner-take-all (run 2000 ms)
Network: choice_a/b/c LIF 20 each; inputs Poisson 100 at 0.012/0.010/0.008 per ms, FixedInDegree
40 x 2 nS; self-excitation FixedInDegree 10 x 1 nS; choices -> inhibitors (LIF 10, tau 10,
c_m 100) FixedInDegree 10 x 1 nS; inhibitors -> choices all-to-all 4 nS, tau 10, e_rev -80.
The content lane's `winner_take_all` example was not used as is: its inputs sit so close to
threshold that the outputs differ hugely even without inhibition (A 16, B 3.6-6.9, C 0.1 Hz with
the referee silenced), which would not show what the referee does. Sweep: K 40/50, w_inh 2/4/8,
w_self 1/2; K 40, w_inh 4, w_self 1 gives a close race without the referee and a clear decision
with it, with the smallest seed spread.
| Step | Kind | Checked (band over 20 seeds; seed 1) |
|---|---|---|
| intro | narrative | |
| predict_no_referee | prediction | "all three, A > B > C" |
| no_referee | manipulation inhibitors.v_th = 20 | inhibitors 0; A >= 50 (60.9-68.7); B [35, 60] (42.5-50.9); C [15, 40] (22.9-32.4) |
| predict_referee | prediction | "A keeps firing, C almost silent" |
| referee | checkpoint | A [14, 30] (19.4-23.9); B [3, 15] (6.6-10.9); C <= 5 (1.19-3.69); inhibitors >= 8 (16.1-18.9) |
| why | narrative | the sweets analogy (subtracting the same amount hurts the smallest most) |
| flip_winner | challenge input_c.rate | C >= 20 and A <= 8. Sweep (20 seeds) of input C: 0.012 -> A 12.6-17.6 (fails), 0.016 -> A 6.6-11.5 (sometimes fails), 0.018 -> A 3.6-7.6, 0.02 -> C 36.6-41.3, A 2.1-6.3 (solution) |
| reflect | reflection | |

## 4. Verification (crate `bionet-lessons-check`, test-only, no runtime dependencies)
Suite `tests/suite`: `common.rs` (run a step on bionet-ref the way engine frames are recorded,
the simulated correct learner, `extras.json` solutions), `lessons.rs`, `explore.rs` (ignored
design aids). Tests:
- `lessons_parse_and_validate`: `Lesson::from_json` (structure, L0xx-L3xx) and
  `validate_with_components(&l, &bionet_ref::builtin::all())` (L4xx) give no errors; ids match
  directories; only builtin components.
- `lessons_follow_teaching_shape`, `lessons_writing_level` (sentence-length lint).
- `extras_are_consistent`: recap, quiz, layout covering every pop, a solution for every
  manipulation and challenge (within the control range; equal to `expect_params`).
- `lessonNN_passes_on_ref` (lesson seed): `check(..).passed`, every prediction graded Passed.
- `lesson03/04/06_robust_over_seeds`; `deterministic_lessons_ignore_the_seed` (02, 05).
- `challenges_reject_wrong_answers`, `manipulations_reject_skipped_changes`.
- `lessons_pinned_values`: the measured values of section 3 (seed 1), tolerance 1e-4.
Design aids: `EXPLORE_DIR=<dir of spec JSONs> ... --run-ignored only explore_specs` and
`SEEDS=20 [LESSON=04] ... --run-ignored only explore_lessons`.

Commands (dn1, per rust-builds.md):
```bash
cd /mnt/c/code/BioNet-lessons && dn1-build check
ssh dn1 'bash -s' <<'EOF'
source ~/rs-env.sh; cd ~/code/BioNet-lessons; export PATH=$HOME/tools/nextest:$PATH
CARGO_TARGET_DIR=~/code/targets/BioNet-lessons-test cargo nextest run -p bionet-lessons-check
EOF
```

## 5. Checker limitations met (recorded in docs/NEEDS.md)
1. No projection parameters in `setup`/controls: e_rev, weight and STDP rates cannot be explored
   by the learner (lesson 02 uses three fixed projections instead of one e_rev slider).
2. No synapse-state probes or weight metric: STDP can only be shown through spike times.
3. No `v_min`, `v_mean` or ratio metric: IPSPs measured as `v_max` in a window; "A fires at least
   k times more than B" cannot be stated, only absolute bands.
4. No parameter change inside a run (protocol steps) and no carry-over between steps: a
   learn-then-test protocol for lesson 05 is impossible.
5. Poisson-dependent checkpoints depend on pop ids through the stream keys; bands are needed.

## 6. extras.json (for the learn lane)
```json
{ "lesson": "<lesson id>", "note": "...",
  "recap": ["..."], "quiz": [{"question": "...", "options": ["..."], "correct": 0, "why": "..."}],
  "layout": {"<pop id>": [x, y]},
  "steps": {"<step id>": {"solution": [{"pop": "...", "name": "...", "value": 0.0}]}} }
```
`recap`, `quiz`, `layout` map 1:1 to learn.md 5.1 `Lesson` fields; `steps.<id>.solution` to
`Step.solution`. Demos (`DemoCue`) and UI tasks were not written: they depend on app geometry.
Challenge hints already live in the lesson (`Challenge.hints`, part of schema 1).
