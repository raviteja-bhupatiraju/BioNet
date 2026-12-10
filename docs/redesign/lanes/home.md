# Lane: home

Worktree `dn1:~/code/BioNet-rd-home` (branch `home`), display 183.

## Contracts for other lanes (stable)

- **`tutorial/path.json`** (spec §4.4) is committed on `home`. 5 stages + project; 24 lessons (2 marked `"optional": true`: 1.2b, 3.5) and 20 challenges (`"kind": "challenge"`, extra fields `"goal"` = student wording, `"level"` 1–4). The **first challenge of each stage** is the stage's featured ★ challenge on the Path; the others show on Home > Challenges. Content lane: change titles/ids/dirs freely, keep the shape. Ids: lessons `pN_M_slug`, challenges `cN_slug`, project `project_open`. Lesson JSON ids are `bionet.path.<id>`.
- **Loader**: any `dir` without a `lesson.json` (or whose lesson does not load) shows as "Coming soon", never as an error. `build.rs` embeds `tutorial/path.json` and `tutorial/path/**/{lesson.json,meta.json,deeper.md}`; `$BIONET_TUTORIAL_DIR` override reads them too.
- **Remix** (for the shell lane's end card):
  ```rust
  // crates/bionet-app/src/mynetworks.rs
  impl BioNetApp {
      /// Copy the running lesson's network into My networks (title "<lesson title> remix"), leave the lesson and
      /// open the copy on a free bench. Returns false when no lesson runs.
      pub fn remix_lesson_network(&mut self) -> bool;
  }
  ```
- **Autosave store** (`mynetworks.rs`): student networks live as `*.bionet.json` in the documents folder (`Paths::docs`, "My networks"). Outside lessons, a network with no path (new, template, example, blank bench) or a path inside My networks is saved silently a few seconds after each change (no dialog, no toast). After an autosave the doc is clean, so no "Save Untitled?" prompt fires. Hook: `crate::mynetworks::tick(app)` once per frame.
- **Home**: `crate::home::HomeState` on `BioNetApp` (`app.home`), `app.home.open` = Home is showing (until the shell's `Screen` switch is merged). `crate::home::show_home(app)` opens it (saves the open My network first). `home_ui(ui, &mut HomeState, &mut HomeCtx) -> Option<HomeAction>` is self-contained; `crate::home::apply(app, action)` performs actions.
- **Merged with main (shell Screen switch)**: `crate::home::startup` calls `crate::home::install(app)` (`app.home_ui = Some(home_screen)`, `app.remix = Some(remix)`) and sets `Screen::Home`. The temporary home hook is gone; `app.home.open` no longer exists (use `app.screen`). Small edits in shell files: `go_home()` and `keep_student_network()` first save into My networks; shortcuts are off while Home shows; a menu action on Home switches to the bench; `dock.rs` test opens the bench after `startup`.
- **Name prompt**: `crate::home::ask_name_due(app) -> bool` (true after path lesson 1.1 is done and there is no profile yet); Home shows the "Keep your progress under a name?" card; the end card may call `crate::home::open_name_prompt(app)`.

## Done
- `tutorial/path.json` (commit 70109a5).
- Loader (`tutorial/data.rs`: `PathManifest`, `TutorialData.path`; path lesson folders load into `data.lessons` by entry id, so gating, opening (tutorial slot), progress and Continue reuse the course machinery; `short_id`/`tutorial_short` accept `bionet.path.`), `build.rs` embeds `tutorial/path.json` + `path/**/{lesson.json,meta.json,deeper.md}`.
- Home (`home/{mod,view,progress,shots}.rs`): hero Start / Continue (one accent button; live mini neuron), "or Open the bench and build · Look at examples · I'm a teacher", name card after lesson 1.1, tabs Path (stage cards, rows ✓/●/◐/○, Coming soon / Full engine chips, featured ★ challenge, open project card), Challenges (cards with goal, level, Solved), My networks (Empty + 6 templates, autosaved networks with rename/delete via right-click), Explore (examples gallery, searchable), Textbook track (course map unchanged; stars and world names removed, D3/test 11), avatar menu (Profile, name, For teachers: Teacher view, Teacher guide; Student guide), Light/Dark toggle.
- Welcome modal replaced: a first start silently makes the "Me" profile (progress kept), the name card renames it.
- `mynetworks.rs`: silent autosave store, templates, remix, rename/delete. Tests: `home::*`, `mynetworks::*`, `tutorial::data::path_*`. Shots: `bionet-app --headless --shot home_all`.

- Merged `main` (shell Screen switch) and hooked in: commits 38c2e6f, 2dc0211, e7387c7, 468b7bc. Check clean (only engine-lane dead-code warnings in `lesson/edit.rs`); home/mynetworks/tutorial/filemenu/dock/glyph/reader tests: 116 pass. Full `bionet-app` suite: the 15 failures left (palette, inspector, problems, layout, construction, shot all_scenes, ...) fail on `main` itself too; none come from home.
- Verified in the real app (display 183, `drive.sh`): fresh start, no Welcome modal, Home with the Path from the content lane's lessons; one click on Start opens lesson 1.1 "Make it fire" on the bench. Headless shots at 1440x900 and 1180x800 in `.scratch/redesign/shots/home/`.

### Classroom batch ("easy to teach with")
- **Per-profile My networks**: with a profile, networks live in `Documents/BioNet/My networks/<name>/` (a `.bionet-profile` marker holds the profile id, so the folder is found again and follows a rename "Me" -> "Ada"; a second student with the same name gets `<name>-<id>`). Without a profile (tests, headless) the documents folder itself.
- **Hand in my work** (`handin.rs`): a `.handin.json` file = network + written answers (Explain it / design sheet, submitted or drafted) + every check with passed/not yet + hints/answers shown + nickname, class code, profile id + date. Written to `Documents/BioNet/Hand-ins/<date>-<name>-<lesson>.handin.json` (one folder per computer for the teacher to collect). Buttons: "Hand in my work" on the lesson end card (challenges and the open project; `CelebrateEvent::HandIn`), on Home's open-project card, and "Hand in" on Home's challenge cards. While a challenge or the project runs, its work is snapshotted to `<My networks>/.work/<id>.handin.json` on every change, so it can be handed in after leaving.
- **Teacher view** (`classroom.rs`, `game/ui/teacher.rs`): Class tab = one row per student with each stage "lessons done/total · challenges solved/total", open project, last active (no stars, XP or ranks); click a name for per-lesson chips. Misconceptions tab unchanged. New **Hand-ins** tab: "Open hand-in files…" (in-app folder browser, defaults to `Hand-ins/`), a table (student, work, date, checks passed, answers written), the selected hand-in in full, "Open the network" puts the student's circuit on the bench. Export tab gains **Export path progress CSV** (`class_code,profile_id,nickname,stage,lesson_id,title,kind,done`, ids `bionet.path.*`); the old class/summary CSV and JSON stay. Class settings: **Highlight stage** replaces Highlight world (`TeacherSettings.highlight_stage`); Home marks that stage card "Today in class".
- **Projector mode**: name menu > For teachers > "Projector mode (big text, light)": light theme, text size 1.35; turning it off restores the previous theme and size (remembered in `home.json`).
- Verified: workspace check clean; the full suite fails only the 15 tests that already fail on `main` (palette, inspector, problems, layout, construction, shot all_scenes, ...); `game_teacher` scene now expects the Path table.
- Shots: `home_handin`, `home_projector`, `home_teacher_class`, `home_teacher_handins` (in `home_all`). Fixed a stage-card height feedback loop that showed under text scaling.

### Merge with the shell bench (commits 75930e1, + follow-up)
- Merged main; "Hand in my work" is now on the shell's end card in the guide column (`CelebrateEvent::HandIn`, handled in `apply_end_card`), for challenges and the project. app.rs keeps only `mynetworks::tick` + `handin::tick` hooks on the shell structure.
- Driven on display 183: Home → Start → lesson 1.1 on the bench → ⌂ Home (Continue: 1.1) → My networks → Challenges → Metronome opens → Home → "Hand in" on the Metronome card → toast + `Documents/BioNet/Hand-ins/2026-11-27-me-c1_metronome.handin.json`.
- Fixed while driving: the shell removed the welcome card, so no profile was ever created (progress, My networks and hand-ins were not per profile): Home's startup now always creates the silent "Me" profile. Home re-reads saved work after a snapshot, so "Hand in" appears without a restart.
- Full suite: 13 failures, all in canvas/palette/inspector/problems/layout/construction, the same as on main; none from home.
- Found, not mine: in the Metronome challenge the guide says "Drop the part from the shelf onto its dashed outline" but no shelf is visible during the lesson (the guide occupies the left column), and clicking or dragging onto the ghost does nothing, so the build step cannot be done (shell/engine/canvas). The breadcrumb reads "Lesson 1 › Metronome" for every path entry (shell's place label; path numbers are available from `PathEntry::number()`).

## Decisions
- Path rows: stage card lists its lessons + featured challenge; remaining challenges are on the Challenges tab ("+N more challenges").

## Left / known issues
- Shell: the start splash is drawn over Home but does not block clicks (Home now ignores input while it shows). The splash costs a click/wait before the first spike (acceptance test 1); consider dropping it when Home opens.
- Shell: `tutorial::open_lesson_now` still switches to the Learn workspace (course map in the left pane on the bench); the Guide column is the shell's job.
- P2 not done: Explore filter "Uses what I've learned", "Highlight stage" for teachers, per-profile My networks folders (all profiles on one machine share the documents folder).
- `lesson/playthrough.rs::every_practice_tutorial_lesson_plays_on_ref` iterates `tutorial.data.lessons`, so path lessons (engine `any`) are played there too once content lands; build steps need the engine lane's reference-learner support.
- Remix copies `app.model` as is; if the engine lane marks lesson pops as pinned in the model, the remix should clear that flag.
