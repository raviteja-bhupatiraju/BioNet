# fix2-see lane log (fix round 2: what the student sees and watches)

Branch `fix2-see`, worktree `dn1:~/code/BioNet-rd-fix2-see`, display 187. Owns `lesson/panel.rs` this round.

## Done
- **DN1 voltage lanes** (`plots.rs`): 2 to 4 traced one-cell neurons each get a lane of their own (`lane_heights`,
  `volt_panes`, `paint_volt_pane`): own y-range, the small-change zoom per lane with its "zoomed in" tag, its own
  firing line, a name tag in the part's colour with the current voltage, alternate lane shading; the focused
  neuron's lane takes 60 % (given up when the others would drop under 34 px); a click anywhere in a lane focuses
  that neuron. More than 4 traces, cells of bigger groups or lanes under 34 px keep the shared plot. 2.1's
  listener bump now fills its lane.
- **N10 light traces**: no faded traces on white (1.6 px full colour shared, 2 px in lanes / focused).
- **DN2 watchable runs** (`lesson/plan.rs`, `run.rs`): the player paces by the wall clock (`Player::budget(..,
  now_s)`, at most 100 ms made up per frame), so a window drawing faster than 60 Hz no longer plays lesson runs
  faster than real time; tests (clock not moving) keep the 60 Hz frame. Single runs of 200 ms or less play at
  1/10x while the bar is at 1x or faster (`capture_speed`; not sweeps, not demos; max speed stays max); the card
  says "Slow motion: 60 ms takes 0.6 s." under the progress row. **N11** the Scope's time axis counts seconds
  from 10 s on ("51.1 … t (s)").
- **DN3 no strobing** (`canvas.rs seen_flash`, `paint.rs paint_cell`): a cell lights its whole body only when its
  spikes come at least 1/3 s apart on screen (WCAG 2.3.1: three flashes a second); faster, and always under Reduce
  motion, only its outline glows (kind colour lifted toward the spike colour, 3 px plus a soft outer ring) and
  decays over 250 ms, so steady fast firing is a steady glow. The full flash is solid colours: the body shrinks
  from the flash colour back into the voltage fill (no alpha fade = no grey disc); the halo is the kind colour at
  35 %. Group blobs flash at half the old strength. Small input dots use the same rule.
- **DN4 card at 900x600** (`lesson/panel.rs`, `app.rs`): the pinned action block is at most 45 % of the card under
  a hairline; the story folds to two lines with "More ›" when the whole card (measured unfolded) does not fit
  above the pinned block (no key-word line then); the Run button drops "(1200 ms)", then words, to fit the column;
  the build shelf strip under the card goes away once the step's parts are placed (it comes back if one is
  removed). The top-right "Hint" link is gone (one way: "Need a hint?").
- **Craft 11**: the Rewind view sits in the Scope's own header row (when there are no instrument tabs), so the
  plots keep 34 px more height after every run.
- **Craft 4**: key words are one muted line "Key words: neuron · push · current", each underlined with its gloss on
  hover.
- **DN6**: "IN THIS STEP" lists only values the canvas does not show (a one-cell neuron's push is on its dial), each
  with its part: "Neuron A · Push 250 pA"; 12 px after it.
- **DN7**: a part dropped on a bench of ≤ 6 parts refits when a cell would be under 72 px; a cell's name moves aside
  to stay 8 px clear of its Push dial (`name_left`). 1.2 lays Neuron A and B side by side (lesson layout).
- **DN8**: the first time a neuron the student had turns into a brake, a toast says "Tiring neuron 1 only brakes
  now, so it turns pink: brake neurons are pink." The second group of a colour role (pale cyan, vermillion) draws a
  double outline, so Neuron A and B differ by shape too. (Deep blue `#0072B2` for the second excitatory group fails
  4.5:1 for raster names on the dark plot, so the colour stays.)
- **DN9**: a story or question step with nothing to build in a path lesson of single neurons (`live::ambient_step`)
  keeps the pushes the student set (unless the step sets them) and starts running, so 1.1 "Fill, fire, reset", "In
  your own words" and the end card show the student's own neuron firing.
- Breadcrumb "My network" for an unnamed network (not "My network: My network" / ": Untitled"); window title on
  Home is "BioNet" (`filemenu::network_label`).

- **R8**: "Hand in my work" sits on its own line under Next lesson / Remix on the end card (it ran past the edge).
- **R11** reproduced headless in 4.1 "Make it yours": typing "110" into the Push box gave "00", because the slider
  took each digit as it was typed and snapped "1" to its 10 pA step. Lesson sliders now take a typed value on Enter
  (`update_while_editing(false)`) and have their own ids. Test `typing_into_a_lesson_control_takes`.
- The pinned block takes whatever a short story leaves (so 2.1's whole verdict and explanation show at 1180), at
  least 45 % when the story is long.

## Tests
`each_neuron_gets_its_own_lane`, `a_lane_zooms_on_its_own_small_bump`, `long_runs_count_seconds`,
`fast_firing_glows_and_never_strobes`, `a_cell_name_keeps_clear_of_its_dial`, wall-clock pacing and
`capture_speed` in `plan::tests`. Shot scenes `fs_*` (`see_shots.rs`, `--shot fs_all --theme both`).

## Verified
- Headless `fs_*` scenes in both themes at 1440 / 1180 / 900x600: `.scratch/redesign/shots/fix2-see/{dark,light}/`
  (2.1 lanes with the listener's bump filling its zoomed lane; 1.2 two lanes; Metronome card at 900x600 with
  checklist, controls and a fitting Run; fast firing glow; free bench double outline).
- Real app on :187 (`shots/fix2-see/live/`): Home window title "BioNet"; 2.1 step 1's 60 ms run plays in slow motion
  ("Slow motion: 60 ms takes 0.6 s", 30 ms reached at about 0.4 s); 1.1 at 400 pA: outline glow instead of a white
  disc strobing, time axis "22.5 … t (s)".

## Left / notes
- Accent on Run while the push is 0 (Metronome) belongs to fix2-work. DN5 result-line wording and DN13 stories to
  fix2-words. Canvas edits kept to flash and cell sizing / name placement (fix2-learn owns Learn links and badges).
- `see_shots.rs` is a new file (scenes + the R11 test); `shot.rs`/`lib.rs` register it (one line each).
