# fix3-a lane log (fix round 3)

Branch `fix3-a`, worktree `dn1:~/code/BioNet-rd-fix3-a`, display 186. Helper scripts in `dn1:~/fix3a186/`
(`lane.sh check|build|test|testv`, `full.sh`). Screenshots: `.scratch/redesign/shots/fix3-a/`.

## Done
- **Overlapping links** (`links.rs`, `hit.rs`): `link_geoms` routes forward links shortest first; a link whose curve
  passes through another group's body (12 world units clearance), or runs along a link from the same out dot for more
  than 30 % of its length, bows sideways in 40-unit steps (first away from what is in the way, up to 320) until clear
  (`links::route_clear`, `links::bow`). Backward loops and self loops are unchanged. Painting, hit testing, fit and the
  link chip all use `link_geoms`, so they agree. Links between the same two groups (a fast and a slow synapse) fan
  16 units apart (was 8, which read as one line). Tests `hit::a_link_past_another_group_bends_around_it`
  (Input -> brakes past the crowd: never inside the crowd, < 1/3 of it near Input -> crowd, the short link stays
  straight) and `links_from_one_dot_to_a_column_of_groups_stay_apart`.
- **Duplicate links**: drawing a second link between two groups that are already linked (either way of drawing) is
  refused with the toast "These two are already linked. Click the link to change it." (`snap::ALREADY_LINKED`, in
  `snap::evaluate`, so the drag shows it as an invalid target). A doubled link that comes in another way (file, undo
  history, old work) gets Coach **P015** "Two links from Input to brakes: did you mean one?" with the fix "Remove the
  extra link" (`Fix::RemoveLink`, keeps the first). Electrodes are exempt (two step pulses into one cell are normal);
  links with different synapses are not flagged. Tests `snap::snap_valid_from_poisson`, `problems::p015_…`.
- **DN13 watch lines**: optional checkpoint field `watch` (`bionet-lesson` `StepBody::Checkpoint.watch`, L303 when
  empty); the card shows it instead of "Just watch: there is nothing to change here.", else the generic "Run it and
  watch the Scope: nothing to change here, just see what happens." (`lesson::text::watch_line`). All 27 path
  checkpoints without a build have one (a short story where no guess came before, a short "Run it and watch …" right
  after a guess, so it never repeats the prompt or gives the answer). Path test: every such checkpoint needs one,
  at most 16 words each, writing lint covers them.
- **5.1 strength readout**: no new metric was needed: the format already had projection probes (`record.proj_probes`)
  and trace metrics on a projection (`trace_last` of `w` = mean strength of the probed synapses). What was missing:
  - the built-in engine now records `w` (fix2-learn), so `tutorial::avail::full_engine_needs_step` asks for the full
    engine only for probes of other states or of non-built-in synapses (the Textbook lessons keep NeedsJulia);
  - wording: an observation of `trace_last` on a link's `w` reads "The Learn link grew from 0.3 to about 4 nS"
    (`Measure::Growth`, start = the lesson's weight or the step's `proj_setup`; "shrank from …", "stayed at …").
  5.1 records the Learn link (10 synapses, the same sample the app's own weight probe takes) and its guess step
  observes it. Seen in the real app: "The Learn link grew from 0.3 to about 4 nS" under the listener's count (`15`).
- **DN14 live tuning challenges**: `live` on the "Make it yours" challenges of 1.2 (twice as fast), 1.3 (heavier
  rain), 1.4 (hard to wake) and 1.5 (move the ceiling), window = the run length. Test
  `build_play::a_tuning_challenge_passes_live` (1.5: t_ref 5 while running passes with no capture).

## Decisions
- Watch lines count on their own (<= 16 words), not in the 250-word card total: they take the place of the fixed
  "Just watch" line, which was never counted, and six lessons were already at 246-250 words.
- Duplicates are refused on drawing (also for Lab tools); the Coach handles the ones that arrive otherwise.
- DN14 left out on purpose: steps with projection controls (2.5 stop at 4, Under pressure, Calm the crowd: a live
  projection change is not sent to a running engine), winner-take-all and memory steps (4.x: they can hold their
  old state, so a live window could pass what a fresh run fails), runaway crowds (3.2, 3.3: same risk), one-shot
  timing steps (2.1, 2.2, 2.4, 3.1, 3.4, first-spike metrics), and Stage 5 (learning changes over the run).

## Commits and verification
- `c2e2be1` links, duplicates, P015, watch lines, 5.1 growth line; `d3ba56c` DN14; `cd2cea5` construction dialog
  tests (the demo's E -> I and Input -> E links are now refused as second links, so the tests use free targets).
- main merged (already up to date at `74c4145`). Full workspace suite: 1741 passed, 3 skipped. Clippy: nothing in the
  files this lane touched.
- Real app, display 186: Calm the crowd with a Neuron dropped between Input and the crowd: Input -> crowd arcs over
  it (`03`); Input -> Neuron straight; drawing it again shows the toast (`05`); 2.1 shows its watch line (`07`);
  5.1 growth line (`15`).

## Left
- The Push dial below a cell is not an obstacle for routing (only bodies are); a link may cross a dial.
