# fix3-b lane log (review 3, final fixes: the Designer's six must-fixes)

Branch `fix3-b`, worktree `dn1:~/code/BioNet-rd-fix3-b`, display 187. Helper scripts in `dn1:~/fix3b187/`
(`lane.sh check|build|test|full`).

## Done
- **M1 photosensitivity** (new `light.rs`, `canvas.rs`, `paint.rs`). Nothing large changes brightness more than three
  times a second (WCAG 2.3.1):
  - The flash logic moved from `canvas.rs` into `light.rs` (`seen_flash` now also says whether the cell fires
    fast).
  - **Voltage fill** (`seen_fill`): while a cell's spikes are under 1/3 s apart on screen, its body eases
    (τ 150 ms) to a steady 90 % fill and the reset is ignored. Otherwise it shows the voltage, but drains no faster
    than full to empty in 120 ms. Cells of small clusters get the same treatment.
  - **Group dots and blobs** (`group_light`): a group may flash in full only while its spikes come ≥ 1/3 s apart
    on screen, and never under Reduce motion. Otherwise the whole grid takes a steady tint that follows how busy
    the group is (eased over 0.3 s). The tint goes toward the kind colour on the light bench and toward the lifted
    glow colour on the dark one. Blob brightness uses the eased activity too, so 1.3's 20 cells at 39 /s are a
    steady lit grid.
  - **Input dots**: only a full flash lights the dot. Fast spikes give a ring around it.
  - **Glow colour** (`paint::glow_color`): the kind colour lightened 60 % toward white (no olive on cream).
  - **Test** `see_shots::fast_firing_never_flickers`: it renders 60 successive headless frames of 1.1 at 400 pA
    (56 /s) and of 1.3's 20-cell group in step (39 /s), both themes. It counts mean-luminance reversals of ≥ 0.1 in
    every 48 px square of the canvas and asserts ≤ 3 a second. Against the old canvas it fails ("one neuron at
    56 /s: 7 reversals a second"). Unit tests are in `light::tests`.
- **M2 2.1 at 900x600** (`plots.rs`, `lesson/run.rs`, one line in `app.rs`):
  - `LessonRun::watched()` returns the group whose voltage (`v_max`) the step checks. `PlotsCtx.watched` carries it.
  - When the lanes don't fit, the focused neuron (else the watched one) gets the whole Voltage plot, with its own
    small-change zoom and the "zoomed in" tag. The others stay as legend chips that switch focus on click, and the
    plotted one is outlined.
  - The compact Scope opens on the Voltage tab when the step watches a voltage.
- **M3 guide card at 900x600** (`lesson/panel.rs`):
  - Below 520 px of room for the step, nothing is pinned. The card is one scrolling column: story (folded), the
    controls, Run, goals and result. A new result scrolls into view.
  - The "Nothing makes your neurons fire yet" line is gone from the card (the canvas Coach says it).
  - "Go deeper ›" sits inside the "About this lesson" row (one row).
- **M4 rate badges** (`canvas.rs`):
  - A cell's badge is a pill just under its name. A card's badge goes in the header after the name, or beside the
    card when the header has no room. It never covers a name.
  - Whole numbers, in the part's kind colour, bold.
  - The shown value refreshes at most twice a second.
  - A one-cell group that is still firing is timed by its spike intervals, so a steady 10 /s reads 10 and does not
    flip between 9 and 10.
- **M5 Save dialog** (`filemenu.rs`):
  - Opening a path lesson or challenge with Lab tools on turns Lab tools off (saved). It then opens the learner way:
    the network is kept in My networks and nothing is asked.
  - The remaining Lab-tools prompt says "The results of your last run are not saved yet…" instead of the old
    developer wording.
  - Test `a_path_lesson_opens_without_asking_and_lab_tools_go_off`.
- **M6 regressions**:
  - The breadcrumb is just the network's name (`app.rs`).
  - A goal not met keeps its neutral ring (no red ✗), and "Not yet." is an Info callout, not an amber warning
    (`panel.rs`).
- Merged `main` (fix3-a: link routing, checkpoint watch lines, live tuning challenges) with no conflicts.

## Decisions
- "Fast" is measured in screen time (the wall-clock gap between drawn spikes), so slow motion and fast speeds are
  both covered.
- Spike dots travelling along wires are left as they are (12 px, small area). The Designer listed them as good.
- The compact card threshold is about a 650 px card height (520 px of room above Back / Next).

## Verified
- After the merge, the full workspace suite passes: 1745/1745 (3 skipped).
- Headless 900x600 shots are in `.scratch/redesign/shots/fix3-b/h/`:
  - `fs_l21_600`: the explanation scrolls into view after the run.
  - `fs_metro_600`: Push slider, Run and goal all visible.
  - `fs_bench_1180`: badges sit under the names ("11 /s", "9 /s").
- Real app on :187 (`shots/fix3-b/`):
  - 1.3 "Twenty neurons" running at 39 /s: a steady lit grid. In a 12-frame burst (`m13.png`) the grey mean stays
    between 0.119 and 0.125.
  - 1.1 at 400 pA: a steady 90 % body with a glowing outline. The 12-frame burst (`m11.png`) stays between 0.1403
    and 0.1407, and the shot is `05.png`.
  - Display 187 stopped.

## Left / notes
- 2.1 at 900x600 was checked headless only; it was not driven in the real app (drive.sh window is 1440x900).
- The light-bench grid tint and glow were checked by the test (both themes), not by eye in the real app.
- 1.1's explanation still says "That flash was a spike" (polish item 2, words lane).
