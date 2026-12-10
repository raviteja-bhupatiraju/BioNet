# fix-visual lane log (review round 1, fix round 1)

Worktree `dn1:~/code/BioNet-rd-fix-visual` (branch `fix-visual`), display 189. Home/classroom half done in a
sub-worktree `BioNet-rd-fix-visual-home` (branch `fix-visual-home`, merged into `fix-visual`).

## Done (bench side)
- **D10 light bench**: `Bench::LIGHT` (Designer's values: cream canvas `#FAF8F3`, white cards/plots, amber spike
  flash `#FFB000`, links exc `#00785A` / inh `#B4558F`, accent selection), chosen whenever the theme is Light, so
  projector mode gets it too. `Bench::ink(c)` maps every part/series colour to a light-canvas ink (app pop colours,
  plot palette, nullclines, port dots), so canvas, raster labels and voltage legend still pair.
- **Colour (addendum 11)**: second excitatory group is pale cyan `#A5E3EA` (light ink `#006275`), not the
  Excite/success green. The Designer's teal `#2BB3C0` failed the tritan check against sky blue (dE 5), so I took the
  nearest hue that passes. Light inks were searched for CVD distance (min dE76 23 across protan/deutan/tritan);
  plain darkening merged orange, vermillion and yellow (dE 1.3). Light inks are held to 3:1 on cream/white
  (graphics), not 4.5:1: no 6-colour set reaches 4.5:1 and dE ≥ 15 for all three deficiencies.
- **D11 cells and links**: kind-colour outline, a 2 px dashed firing line (`card_sub`) at the full-fill radius, a
  solid voltage fill, on a spike the whole body takes the flash colour (white dark / amber light) and a halo spreads
  to +40 %; the flash is held for at least 120 ms of real time (`seen_flash`), so fast runs still show every spike.
  Links 2.5 px minimum, spike dot 12 px with a glow in the link colour, arrowhead ~14 px, Inhibit ends in a 4 px
  bar (─┤): told apart by shape. Wire labels only on hover/selection, in words ("Excite · medium",
  `links::strength_word` relative to the default strength). Single 2 px accent selection ring (cells and cards).
- **Reduce motion**: no halo and no travelling dot; the body still lights up for a spike (before, Reduce motion hid
  spikes entirely).
- **D13 tooltips** at the pointer (`on_hover_text_at_pointer`), plain words: "in: inputs arrive here", "out: spikes
  leave here", "Neuron 2 · click to see its voltage", "firing line: …" on the dashed ring.
- **D5 (non-lesson)**: selected chips/segments/tabs neutral (`selection` = `bg_active` + `text`), text links
  `text_muted` (underline on hover), plain "Scope" label (no pill), shelf link-kind chip neutral, done step dots
  muted (green only in the card).
- **D16 900x600**: below 700 px high the Scope is a 190 px strip that shows one card with `Spikes | Voltage` tabs
  (the Designer's 130 px left no room for the card under the tab and rewind rows); the strip is capped at 45 % of
  the column at any size. The folded guide opens on each new step and folds once the student acts on the canvas.
- **Addendum 11**: no unsaved "•" in the title for learners (Lab tools keeps it).
- **Craft fixes** (designer §3): 1 empty bench row centred, illustration drawn with cell glyphs; 2 shelf footer gets
  12 px; 3 challenge story regular, action sentence bold (minimal `lesson/panel.rs` edit); 5 running row truncates;
  6 Explain box placeholder; 8 ghost pop drawn as a dashed cell glyph for one-cell neurons, name under it
  (cards keep the dashed box, label below, no "Add … here" overflow); 10 single selection ring; 13 no dial tooltip
  while dragging; 14 dots already had titles and back-navigation.

- **T15 projector**: Light now brings the light bench; projector mode also raises Plot text to Large (restored on
  exit) and refits the network to the smaller canvas. Settings' note now says Light makes the bench light.
- **Flash timing** (seen in the real app): a fixed 120 ms hold kept a 39 Hz neuron amber all the time, hiding the
  fill. The hold is now 40 % of the on-screen gap between spikes (1 frame to 80 ms) and fades over the fill.

## Done (Home and classroom, branch fix-visual-home, merged)
- **F13 + T12 Continue** (addendum 10): last opened entry unfinished → resume it at its step (earlier steps done);
  challenges/project count only after real work; else the next unfinished path item. One ● (the Continue target),
  ◐ for started. Tested in-session and after a simulated restart (the "back to step 1" report did not reproduce).
- **F12**: reopening an unfinished challenge or the project restores the saved step, parts, links and controls; a
  work file is written only after real work, so peeking makes no work and no "Hand in" (F20).
- **T5**: hand-ins carry the controls of the last passing run; check lines use `say`; control-range lines gone.
- **T16**: teacher chips name challenges ("Metronome done"; ✓ is on the banned-glyph list).
- **D15**: 180 px hero after 1.1 and on other tabs; one-row name card ("Have a class code?"); Explore "Start here"
  (hand-made examples, easiest first), 8 topic chips + More topics, "From the textbook", no coloured strips, neutral
  chips, muted difficulty dots; templates 4 per row; calm Textbook track with one reading-mode line; stage subtitles
  wrap; Open project card in the free cell. Path rows visible at 1180x800.
- Craft 7 (end card "Keep your progress? Add a name →"), 9 (no empty title row on Home with the system frame; ⚙
  next to Me), 12 (one next marker); ★ replaced by a muted "Challenge" chip.
- Tests: Continue resume (also across restart), peeked challenge never Continue, Explore order, one ● marker,
  solved challenge keeps its push, chips name challenges, Remix → My networks, autosave survives quit/restart.

## Not mine / left to other lanes
- D11.5 minimum on-screen cell size and the fit that includes dials and ghosts: fix-build (Designer response).
- Craft 4 (key-word chips), 11 (Rewind row → Scope header; F7 owns Rewind), card order: fix-build / fix-live.
- Labels ("neuron_a"), window title, Add instrument / Toolbox words: fix-words.

## Known issues
- At 900x600 the Home hero plus name card leave only the top of the Path visible (scroll).
- At 900x600 the folded guide opens over the canvas on each step and covers the dial until the student acts
  (fix-build's D4.6 "push, not overlay" would fix it).
- Link hover tooltip still lists the technical readout (weight, e_rev); the wire label says it in words.

## Verification
- Shot scenes `fv_*` (`bionet-app --headless --shot fv_all --theme both`): lesson 1.1 running, 1.2 ghost, two
  linked neurons with a selected link, empty bench, at 1440x900, 1180x800, 900x800 and 900x600.
  Screenshots: `/mnt/c/code/BioNet/.scratch/redesign/shots/fix-visual/{dark,light}/`.
- Real app on display 189 (fresh profile, `drive.sh`): Home → Light → Start: light bench, 1.1 free-running; dial
  at 170 pA fills the body to the dashed firing line without firing; above threshold the body flashes amber with
  the fill between spikes. Free bench: centred empty state, two Neurons, Coach push, Excite link: wire says
  "Excite · medium", tooltips "Neuron 2 · click to see its voltage" and "out: spikes leave here" at the pointer,
  both cells flash (`live-*.png`). Home half: `shots/fix-visual/home/{dark,light,live}/`.
