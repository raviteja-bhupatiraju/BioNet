# BioNet redesign: build spec (v1, 2026-11-27)

Read with: `00-brief.md` (goal), `decisions.md` (rulings D1–D14), the Designer's `designer/02-proposal.md` rev 2 (screens, wireframes, vocabulary §7, visual language §6, Build step §3d, canvas look §5b), the Teacher's `teacher/02-learning-path.md` rev 2 (stages, lesson template §2, puzzles §4, open project §5, classroom §6, buildable specs §9, checker extensions §10), and the Critic's acceptance tests (`critic/01-audit.md` §5). Where those documents disagree, `decisions.md` wins; where this spec is silent, the Designer owns layout/look and the Teacher owns content.

## 1. Product in one paragraph

BioNet opens on **Home**: one hero card ("Make your first neuron fire · Start"), Continue, the **Path** (5 stages + Open project, each lesson a row), **Challenges**, **My networks** (autosaved, New from template), **Explore** (examples), and a **Textbook track** tab (the existing 78-lesson course, unchanged). Everything opens on the **Bench**: bench bar on top, the left column is the **Guide** (lesson card) during a lesson or the **Shelf** (parts) otherwise, the canvas in the middle, the **Scope** strip directly under the canvas, **Details** on the right only when something is selected. **Lab tools** is a labelled toggle in the bench bar that brings back protocols, sweeps, instruments, the log, export, seed/engine and the full menus.

## 2. Lanes, ownership, branches

Integration repo on dn1: `~/code/BioNet-rd` (branch `main`, baseline commit). Each lane is a git worktree `~/code/BioNet-rd-<lane>` on branch `<lane>`, mounted on the host at `/home/main/dn1code/BioNet-rd-<lane>` (sshfs) so the Read/Edit/Write tools work on it. Builds and tests run over ssh in that worktree with its own target dir. The coordinator merges lane branches into `main` and tells lanes to `git merge main`.

**File ownership** (a lane may make small, surgical edits outside its set when unavoidable; say so in the commit message):

| Lane | Owns | Delivers |
|---|---|---|
| **engine** | `crates/bionet-lesson/**`, `crates/bionet-ref/**`, `crates/bionet-analysis/**`, `crates/bionet-tutorial-check/src/**` (runner support only), app `lesson/run.rs`, `lesson/plan.rs`, `lesson/tasks.rs`, new `lesson/ghost.rs`, `lesson/structure.rs` | §4 lesson-format extensions and their app runtime; editing inside lessons; new built-in components |
| **shell** | `app.rs`, `workspace.rs`, `titlebar.rs`, `ribbon.rs`, `transport.rs`, `menubar.rs`, `sidedock.rs`, `dock.rs`, `onboarding.rs`, `docio.rs`, `filemenu.rs`, `settings.rs`, `lesson/panel.rs` *placement* and visual style, `lesson/hud.rs`, `lesson/celebrate.rs`, `game/**` UI quieting, `theme.rs`, `widgets.rs` | §3.2 bench, §3.3 bench bar, guide column, Lab tools toggle, no learner dialogs, game quieting, visual language |
| **home** | new `home.rs` (+ submodules), `tutorial/map.rs`, `tutorial/data.rs` loading, `build.rs` embedding of `tutorial/path/**`, `examples.rs`, `userlib.rs`, `storage.rs`, new `mynetworks.rs` | §3.1 Home, Path/Textbook track/Challenges/My networks/Explore, autosave store, templates |
| **canvas** | `canvas.rs`, `paint.rs`, `lod.rs`, `hit.rs`, `interaction.rs`, `palette.rs`, `catalog.rs`, `inspector.rs`, `model.rs`, `construction.rs`, `problems.rs`, `instruments/mod.rs` (probe sync only) | §3.4 shelf, defaults, Excite/Inhibit, cell drawing, probe at any zoom, Coach line, Details "what matters" |
| **content** | `tutorial/path/**`, `tutorial/path.json`, `tutorial/glossary.json` additions, `docs/guide/student-guide.md`, `docs/guide/teacher-guide.md`, new tests in `crates/bionet-tutorial-check/tests/suite/path*.rs` | §5 lessons, challenges, open project, guides |

Shared hot files: `lesson/panel.rs` (engine adds step widgets for build steps and labels; shell moves and restyles it — engine edits functions that render step bodies, shell edits the container/placement), `app.rs` (shell owns; others add at most a one-line hook and say so).

## 3. UI requirements

### 3.1 Home (home lane)
- Opens on launch, full window, **no modal**. First launch: hero "Make your first neuron fire · about 5 minutes · no science needed" with one accent **Start** button → opens path lesson 1.1 on the Bench. Below: "or Open the bench and build · Look at examples · I'm a teacher".
- Returning: hero becomes **Continue: <next lesson>**. Tabs/sections: **Path** (stages as cards with their lessons as rows: done ✓ / next ● / not yet ○; challenge rows marked "Challenge"; Open project at the end), **Challenges**, **My networks** (autosaved student networks, New: Empty / from template ×6), **Explore** (today's examples gallery, searchable), **Textbook track** (today's course map, unchanged content, with a one-line explanation "The full course that follows the textbook *Brain Simulation*. Optional.").
- Nickname/avatar/class code are asked **after lesson 1.1** ("Keep your progress under a name?"), from the end card; Profile is reachable from an avatar button on Home. "For teachers" (teacher view, guide) from the avatar menu and the "I'm a teacher" link.
- Data: `tutorial/path.json` (§4.4). Progress for path lessons reuses the existing tutorial progress store keyed by lesson id.

### 3.2 Bench (shell lane)
- Remove the Learn/Sandbox/Analyze switcher from the screen. Internally: lesson open ⇒ guide column; no lesson ⇒ shelf; Lab tools on ⇒ Analyze tabs.
- Left column 320 px: Guide (lesson card, today's `lesson/panel.rs` content restyled: eyebrow "STEP 3 OF 6", verb title, body, step's controls, one accent action, Back/Next pinned at the bottom, "Under the hood" and "Go deeper" collapsed) or Shelf (canvas lane renders the shelf contents).
- Canvas centre; **Scope strip under the canvas** (raster + voltage side by side), not in a separate dock.
- Details on the right only when a part is selected; Esc/empty click closes it. The Go deeper reader opens as a drawer in that right column.
- Remove the canvas goal HUD duplicate; at most one one-line callout anchored to the target object (reuse `highlight`/`show_target`).
- Lesson step opens on the **step**, never on the reading. Leaving a lesson never asks to save; the lesson state is simply left (student networks autosave — home lane provides the store).
- Learner mode (Lab tools off): **no** save/preserve/restart-recording/"Save Untitled?" dialogs anywhere (New, Open example, Next lesson, Restart, Space). Changes that would need a rebuild just rebuild.
- Game layer: no stars, XP, rank, streak or badge UI on the bench or path; no toasts during lessons; the full-screen celebration modal becomes an end card in the guide column ("Lesson done · You learned … · Next lesson ▶ · Remix this ✎"). Profile page may show detector achievements quietly.

### 3.3 Bench bar (shell lane)
One 48 px row replacing the ribbon + review row: `⌂ Home` · breadcrumb ("Stage 1 › Make it fire" or "My network: Rhythm maker ✎") · step dots · Undo/Redo · **Run/Pause** · Step · speed · time · **Lab tools** toggle (labelled) · ⋯ (menu with File/Edit/View/Help items). The bench-bar Run is the same action as the card's Run on run steps. The review scrubber appears in the Scope strip when paused with data. Menus default to File/Edit/View/Help (~22 entries); Lab tools adds the Simulation/Tools menus and the status bar.

### 3.4 Building (canvas lane)
- Shelf tiles: **Neuron** (`lif`, 1 cell), **Tiring neuron** (`adaptive_lif`, 1 cell), **Random spikes** (`poisson`), **Steady beat** (`regular_input`), **One spike** (`single_spike`); links: **Excite**, **Inhibit**, **Learn** (`exp_cond_stdp`). "More parts" opens today's full catalog. Search ranks plain words ("one spike", "at a time", "take turns", "brake", "rhythm"). A lesson's `allow` list restricts tiles (others greyed with "Not needed in this lesson").
- New neuron = 1 cell; groups keep a Size control. A 1-cell group is drawn as a **cell** (dendrites, body, axon; the body fills toward a firing ring with voltage; flashes on a spike). Big groups keep the dot grid. Spike flash visible at any zoom.
- New links: if both ends ≤ 12 cells, all-to-all; else today's random pattern. Default strength by fan-in, start from `w = clamp(30 / n_senders_per_target, 0.5, 25) nS` excitatory, Inhibit = `e_rev −80` and 2× strength; **calibrate on bionet-ref** so that 1 Random spikes (default rate) → 1 Neuron fires, 1 Neuron (firing) → 1 Neuron fires, and 1 Inhibit link from a firing neuron visibly silences a weakly driven neuron. Write the calibration as a test.
- Link chip on a new wire: `[Excite | Inhibit]` switch + strength slider; Details for links shows the same at the top, raw parameters under "More settings".
- Probe: clicking a group (any zoom) probes its nearest neuron; lessons auto-probe as declared.
- **Coach line**: the top problem from `problems.rs` as one line at the canvas bottom edge with one fix button. New problems: "This link has no synapses" (fix: connect all), "This brake is too weak to matter" (fix: make stronger), "Nothing drives this neuron" (fix: add Random spikes).
- Details "What matters": 2–3 plain-named controls first (Neuron: Push, Size; Random spikes: Rate; link: Excite/Inhibit, Strength), everything else under More settings. Plain names with units as secondary text (Designer §7 vocabulary).

## 4. Lesson format extensions (engine lane) — the contract with the content lane

All new fields are optional; old lessons stay valid. Validation in `bionet-lesson/src/validate*.rs`; types in `format.rs`/`ext.rs`; serde names exactly as below.

1. **E1 ghost slots.** `Step.build: [{"pop": "<id>"} | {"proj": "<id>"}]`. Listed ids exist in `network` but are absent from the student's canvas until the student creates them: the canvas draws a dashed ghost (outline for a pop at its `layout` position; dashed arrow for a proj); dropping the matching shelf part on/near the ghost (or any part of the same component, then auto-snapped) or dragging the matching link creates it with the lesson's spec. Conditions on a missing element fail with `"Add the <label> first"`. Once created, an element stays for the rest of the lesson. `lesson/ghost.rs` owns ghost state and drawing (called from the canvas overlay via one hook).
2. **E2 free-build step.** `Step.free_build: {"allow": ["bionet.lif", …], "max_pops": 8}` and optional lesson-level `"solution_network"` (a NetworkSpec used by "Show the answer"). During the step the student's canvas edits are merged into the run's NetworkSpec; lesson pops are **pinned** (cannot be deleted/renamed/resized; params editable only if a control allows). Shelf limited to `allow`.
3. **E3 role match.** `XQuery.pop_any: {"component": "bionet.lif", "exclude": ["<id>"…]}` instead of `pop`: evaluates on every matching pop (including student-made ones) and passes if any pop passes.
4. **E4 structure conditions.** `XCondition` variants `{"kind":"has_proj","pre":…,"post":…,"sign":"exc"|"inh"|"any"}` (pre/post may be `{"component":…}` matchers), `{"kind":"path_exists","from":…,"to":…,"min_len":n}`, `{"kind":"count_pops","component":…,"test":{…}}`. Evaluated on the run's NetworkSpec; reuse `bionet-game-data/src/detect.rs` helpers. Live-evaluated in the guide (structure goals tick as the student edits).
5. **E5 predictions never scored** (shell lane implements in game/score display; engine lane keeps data).
6. **E6 student labels.** Lesson-level `"labels": {"<pop>.<param>": {"text": "Push", "unit": "pA", "scale": 1.0}, "<pop>": {"text": "Listener"}}` used by controls, check texts and canvas group names; per-condition optional `"say": "…"` shown to students instead of the machine description; per-step optional `"under_the_hood": "…"` (markdown, collapsed). Display only.
7. **E7** a proj control whose name is `e_rev` with exactly the values 0 and −80 renders as an `Excite | Inhibit` switch.
8. **E8/E9 built-in components** in `bionet-ref`: `single_spike`, `regular_input`, `adaptive_lif` (semantics from `components/*.bn`; add golden/parity tests against the Julia engine where the test harness allows; at minimum deterministic unit tests and agreement with hand values).
9. **Editing inside lessons**: lift the ~11 edit locks (Critic `02-response.md`), protect pinned pops, and make graded runs use the live canvas network (they already build from it, `lesson/run.rs`).
10. **Path lesson runner support** in `bionet-tutorial-check` (reference playthroughs of `tutorial/path/**` on bionet-ref, including build steps: the playthrough performs the build by inserting the ghost elements / solution network).

### 4.4 Path manifest (home + content lanes)
`tutorial/path.json`:
```json
{
  "schema": 1,
  "title": "Build a brain",
  "stages": [
    {"id": "s1_spark", "number": 1, "title": "Spark", "subtitle": "One neuron", "summary": "…", "minutes": 45,
     "lessons": [
       {"id": "p1_1_make_it_fire", "dir": "path/s1_spark/p1_1_make_it_fire", "title": "Make it fire", "kind": "lesson", "minutes": 6},
       {"id": "c1_metronome", "dir": "path/s1_spark/c1_metronome", "title": "Metronome", "kind": "challenge", "minutes": 10}
     ]}
  ],
  "project": {"id": "project_open", "dir": "path/project_open", "title": "Your own network", "kind": "project"}
}
```
Each `dir` holds `lesson.json` (existing format + §4 extensions), optional `deeper.md` (Go deeper text, reader format), optional `meta.json` (pins). Lesson ids are `bionet.path.<id>`.

## 5. Content (content lane)
Write the Teacher's path (`teacher/02-learning-path.md` rev 2): Stage 1 and 2 lessons and challenges first (built-in engine, calibrated on bionet-ref, each with a passing reference playthrough test), then Stages 3–5, challenges (§4 puzzles; those needing unimplemented checks wait for the engine lane), the Open project (§5), glossary additions, and rewrite of the student and teacher guides for the new product. Card text ≤ 250 words per lesson, no equations on cards, hook → predict → do → see → explain → make it yours. Steps that need E1/E2/E4 use them once the engine lane merges them; until then write the today-fallback and switch later.

## 6. Done means
- Every lane: `cargo check --workspace --all-targets` clean, its own tests green, the whole suite green at merge (baseline: 932 pass). Screenshot tests whose expected texts change are updated, not deleted.
- The Critic's 12 acceptance tests, verified by driving the real app (`drive.sh`) after integration, by the review team.
