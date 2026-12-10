# fix4-shell lane log (polish round: card, Home, words)

Branch `fix4-shell`, worktree `dn1:~/code/BioNet-rd-fix4-shell`, display 187 (stopped). Helper: `dn1:~/fix4shell187/lane.sh check|test|build|full`.
Screenshots: `.scratch/redesign/shots/fix4-shell/`.

## Done
1. **Critic L5, card clipping** (`lesson/panel.rs`, `plots.rs`, one line in `app.rs`)
   - The 900x600 part was already fixed by fix3-b (one scrolling column). The project build card at 1440 now uses that
     column too, because its parts strip leaves less than 520 px. Checked in the real app: after a failed run, the
     "Not yet" box and the reason are fully in view (`26.png`).
   - Pinned mode: a new result scrolls into view inside the pinned block (`show_new_result`, shared with the compact
     column). Once the story is folded, the pinned block may take 55 % of the card (was 45 %).
   - The compact Scope remembers its Spikes/Voltage tab per lesson step (`plots::compact_tab_id`). Before, one tab was
     kept for the whole app, so 1.1 left it on Spikes and the 2.1 guess opened on the hidden card. Test
     `a_step_that_watches_a_voltage_opens_the_compact_scope_on_it`. In the real app at 900x600, the 2.1 guess
     opens on Voltage and shows the zoomed bump, the verdict and the explanation (`17.png`, `19.png`).
2. **Critic L6, counts** (`tutorial/data.rs`, `home/progress.rs`, `home/mod.rs`, `classroom.rs`)
   - New `PathStage::walk_counts`, `PathStage::challenge_counts` and `PathManifest::walk_counts`. Home's stage cards,
     the Path tab label and the Teacher view all count with these.
   - A stage counts its lessons plus its first challenge ("1 of 6"). The Path counts the project too.
   - The Teacher cell reads "1 of 6 · challenges 0/3".
3. **Designer #9 / DN17 Home** (`home/view.rs`, `examples.rs`)
   - The tab label reads "Path · 0 of 28".
   - Challenges are one grid in Path order: 4 columns at 1100 px and up, with no hole per stage. The "Challenge" chip
     is replaced by a faint "Stage N".
   - One difficulty scale, `examples::paint_difficulty`: three dots, Easy/Medium/Hard. Challenge level 4 reads Hard.
   - "Hand in" shows only on a solved challenge.
   - Explore topics: single neuron, links, timing, rhythm and learning come first. The `synapses` and `oscillation`
     tags now read "links" and "rhythm", and search still finds the old names.
4. **Designer #11, words**
   - Empty raster: "No spikes yet. Give it a bigger push or a stronger link."
   - A key-word chip shows the word the text uses ("firing line", not "threshold"). It keeps the term for
     inflections ("spikes" shows "spike") and for part names (`glossary::terms_in_list`).
   - `Goal.quiet_pass`: a passed check that only asks for a spike (≥ 1), or for a voltage to stay at rest, shows its
     text and the tick, with no value. Examples: "The listener stays at rest ✓", "One of your neurons fires ✓". The
     1.1 goal now says "The neuron fires" (small edit to `p1_1_make_it_fire/lesson.json`).
   - "History full…" is hidden in Path lessons (`research/status.rs`, using the new `BioNetApp::path_stage`).
   - The link hover's "Each spike arrives … ms later" is hidden in Path stages 1–4 unless Lab tools are on
     (`CanvasFrameState.link_delays`, `links::link_readout(.., delay)`).
5. **Designer #12, free bench at 900** (`palette.rs`): the "Browse examples…" footer sits under a hairline, below
   the shelf's scroll area, with its own room.
6. **Critic L7, Explore words**: the What to watch / Try this texts of the 12 "Start here" examples use the
   Details names instead of parameter ids (Tiring per spike, Adaptation fade time, Leak time, Rest time after a
   spike…). Book examples are unchanged.

## Verified
- After merging `main` (fix4-canvas: one conflict in the `CanvasFrameState` fields, kept both sides), the full
  workspace suite passes: 1769/1769 (3 skipped). Head `0290289` (the last commit only restores main's `.omo` evidence PNGs, which test runs rewrite).
- Real app on :187: Home Path/Challenges/Explore, an Explore note, 1.1 (goal tick, firing-line chip, raster line),
  2.1 at 900x600 (stays at rest ✓, hover without the delay line, guess on Voltage), and the project build card
  with a failed run at 1440.

## Left / notes
- The compact Scope on an empty bench can open on Voltage when a neuron of the last network is still the focus.
  This was already the case before this lane.
- The project's pinned layout at 1440 is not reached any more (the parts strip makes it compact). The
  pinned-scroll change applies to lessons without a parts strip.
