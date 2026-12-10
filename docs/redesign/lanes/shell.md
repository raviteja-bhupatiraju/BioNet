# Shell lane log

Worktree `dn1:~/code/BioNet-rd-shell`, branch `shell`. Owns app.rs, workspace.rs, titlebar.rs, ribbon.rs,
transport.rs, menubar.rs, sidedock.rs, dock.rs, onboarding.rs, docio.rs, filemenu.rs, settings.rs, theme.rs,
widgets.rs, lesson/panel.rs (container), lesson/hud.rs, lesson/celebrate.rs, game/** UI quieting.

## Contract for the home lane: `Screen` switch (app.rs)

```rust
pub enum Screen { Home, Bench }          // app.screen
pub type HomeUi = fn(&mut egui::Ui, &mut BioNetApp);
pub type RemixFn = fn(&mut BioNetApp);
app.home_ui: Option<HomeUi>              // None = Home falls back to the bench
app.remix: Option<RemixFn>               // None = remix_on_bench()
```

- Install Home with a one-line hook in `BioNetApp::startup` (app.rs; say so in the commit):
  `app.home_ui = Some(crate::home::home_ui); app.screen = Screen::Home;`
  `home_ui` gets the whole window below the title row (menus, title, window buttons stay; the bench bar is not drawn
  on Home). File windows and toasts still work on Home.
- Entry points to call from Home (all on `BioNetApp`, none ever asks to save):
  - `open_bench()` — show the bench with what it holds ("Open the bench and build", Continue on a free network).
  - `bench_new()` — a new empty network on the bench.
  - `bench_lesson(entry)` — lesson `entry` of `app.lessons` (path lessons: push a `LessonEntry` there, then call this).
  - `bench_course_lesson(id)` — a Textbook-track lesson by id.
  - `bench_example(i)` — example `i` of `app.examples`.
  - `go_home()` — what the bench bar's ⌂ Home does (leaves the lesson silently, `screen = Home`).
  - `remix_lesson()` — the end card's "Remix this ✎"; set `app.remix = Some(your_fn)` to copy into My networks.
- Learner mode never shows save/restore dialogs. When a learner leaves a dirty free network (New, example, lesson,
  quit), `keep_student_network()` (filemenu.rs) writes the recovery copy; at the next start that copy simply comes
  back on the bench. Home's My networks store should replace this: call your autosave from `keep_student_network`.
- `app.lab_tools()` = Lab tools on (internally `workspace == Research`).

## Status
**Bench merged** (6ca6660: shell 54191f4 + main with home, engine, canvas, content; check clean). Latest: 299c280 (merged main again after 0240e13; workspace check clean; bionet-app 808/808 pass).

## Done
- M1 learner mode: no save / preserve / restart-recording / rewind / "Save Untitled?" / restore dialogs while Lab
  tools is off (New, Open example, lessons start/leave/restart/next, Space and rebuilds, quit). Lab tools on keeps
  today's guards. Tests: `learners_are_never_asked_to_save`, `learners_rebuild_and_rewind_without_a_question`.
- Screen switch + entry points (above); bench drawing moved into `bench_frame`. Until `home_ui` is installed,
  Home shows the course map ("Textbook track", `course_home`) so ⌂ Home always works. Opening a lesson from any
  screen switches to the bench automatically.
- M2 one bench: switcher gone; left column (`guide_column`) = guide card (eyebrow STEP n OF m, verb title, body,
  hints ladder, About this lesson, Go deeper link, Back/Next pinned) or the end card, else the shelf
  (`palette_ui`, canvas lane restyles). Right column only on selection (Details) or for the Go deeper / part help
  drawer, ✕ and Esc close; Lab tools = today's tabs (Details, Setup, Sweep, Log, Part help) + Problems + status bar.
  Scope strip under the canvas with the "Rewind view" scrubber when paused with data. Canvas goal HUD removed;
  `lesson/hud.rs` now draws one callout ("Click this group") at the object of the step's next task.
- M3 bench bar (`ribbon.rs`): ⌂ Home · breadcrumb (lesson, or "My network: name" with rename) · step dots ·
  Undo/Redo · Run/Pause · Step · Speed · time · labelled **Lab tools** toggle · ⋯ (Restart/Exit lesson, demo,
  Show the answer, Go deeper, help, settings). Bar Run = card Run on run steps (`bench_run`, also Space); card Run
  carries the accent until the step is done, then Next does. Menus: File/Edit/View/Help, 21 entries
  (`LEARNER_MENUS`/`learner_row`); Lab tools adds Simulation/Tools/Learn and every row. Engine pill only with Lab
  tools or when the engine has a problem.
- M4 game quieting: no banners ever, no star/XP/hint-allowance lines in the card (strip keeps only "debrief is
  optional · Skip it"), celebration modal → end card in the guide (Lesson done · You learned · Next lesson ▶ ·
  Remix this ✎ · quick check · Do it again · Home), no welcome card at start, no game toasts during lessons, no
  stars on the course map.
- Responsive (`workspace::bench_layout`): 1440 → 320 guide + 340 Details column; 1180 → 280 guide, Details as a
  floating sheet; 900 → guide folds to a 44 px rail ("2/7") opening over the canvas, Details as a bottom sheet,
  bar keeps Home/Run/Step/time/⋯.

## Decisions
- The internal `Workspace` enum stays: Lab = bench, Research = Lab tools on; Learn is retired from the screen.
- The window title row stays (menus, title, window buttons for the custom title bar); the bench bar is the 48 px
  work row under it. The ⋯ menu holds lesson actions and the narrow-window overflow.
- Add/Link/Probe are not in the bar (spec §3.3 list); the shelf and canvas do that.
- The Extra-labs picker of the old Lesson tab is removed (lesson lists live on Home).

## Later fixes (after the merge)
- Splash and engine (D8): no splash for learners; a slow full-engine start falls back to the built-in engine by
  itself; fallback notices go to Help > Recent messages for learners (sticky toast only with Lab tools); engine pill
  only with Lab tools or on failure; Home shows no menus (title only).
- Breadcrumb for path lessons from path.json: "Spark › 1.1 Make it fire", "Spark › Challenge: Metronome".
- Guide body text at 15 px (Designer type scale) inside the guide column only.

## Verified
- Build and free-build steps show the shelf (the step's allowed parts, others greyed) under the guide card; a
  click or drag adds the part (test `build_steps_keep_the_shelf_under_the_guide`).
- bionet-app after merging main at 299c280: 808/808 pass.
- Real app on :182 (1440x900): Home opens directly (no splash, no menus); Start opens 1.1 on the bench with the
  guide on the step, breadcrumb and dots in the bar; bar Run ran the step's 1200 ms capture, the goal ticked and the
  accent moved to Next. Headless shots at 1180 (Details sheet) and 900 (rail, bottom sheet, callout) checked.
  Screenshots: /mnt/c/code/BioNet/.scratch/redesign/shots/shell/.

## Left / known issues
- At 900 px the guide starts folded (rail "2/7"); a first-time learner may need the chevron. Consider opening it
  when a lesson starts.
- The Scope strip's bottom axis labels sit tight at 900 px tall windows (instruments layout, not shell).
- The window title row still carries the project title with the unsaved "•" for learners.
