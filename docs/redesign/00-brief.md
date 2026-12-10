# BioNet redesign: shared brief (2026-11-26)

## The owner's request (verbatim)

> This seems to be functional, but it is still too confusing to a new user. It's just not intuitive. Let's say I give this to a bright high school student, can he be expected to easily learn from it and become an expert by the end, building his own creative networks? I don't feel so. Take this as a goal and redesign its UI, workflow and content to make it easy to use, teach with and master. Don't expect the user to necessarily have read the book.

The owner is away for ~12 hours and cannot answer questions. Make decisions; record them in `docs/redesign/decisions.md`.

## The goal, as a test

A bright high-school student, with no neuroscience and no book, opens BioNet alone. By the end they:
1. learn quickly and without getting lost (first spike within 2 minutes, never "what do I do now?"),
2. understand what they built (neurons, synapses, inhibition, learning, dynamics) in their own words,
3. become an expert: design and build their *own creative networks* from scratch, and explain them,
4. and a teacher can use it to teach a class.

Everything we change is judged against this.

## The team

- **Critic** (`docs/redesign/critic/`): the sceptic. Plays the student for real, finds every confusion, rejects vague fixes, checks claims against the running app.
- **Designer** (`docs/redesign/designer/`): world-class product and interaction designer. Owns information architecture, the screen layout, the visual language, the flows.
- **Teacher** (`docs/redesign/teacher/`): master teacher of high-school science and computational thinking. Owns the learning path, the content, the scaffolding from first spike to independent creative design, and what a classroom teacher needs.

They read each other's files and answer in `docs/redesign/discussion.md` (append-only, each entry headed `## <Role> → <Role>: <topic>`). The coordinator (main session) merges their work into `docs/redesign/spec.md`, which implementer agents build.

## What BioNet is

Rust (egui/eframe) desktop app plus an optional Julia simulation engine (the built-in Rust engine `bionet-ref` runs everything basic). A companion to the textbook *Brain Simulation* (A. S. Maida). About 115k lines of Rust. Read `docs/guide/architecture.md` first, then `docs/guide/student-guide.md` (it describes the current UI exhaustively — itself a symptom).

Main surfaces today (`crates/bionet-app/src/`):
- Shell: `app.rs`, `menubar.rs`, `titlebar.rs` (ribbon: Home/Build/Simulation/Recordings), workspaces Learn | Sandbox | Analyze, status bar.
- Building: `canvas.rs`, `palette.rs` (Toolbox, 63 `.bn` components), `inspector.rs` (Properties), `construction.rs`, Network actions (Ctrl+K).
- Seeing: `plots.rs` (Scope), `instruments/` (phase plane, f-I, etc.), `problems.rs`.
- Learning, in several overlapping systems: the course `tutorial/` (8 units, ~80 lessons tied to book chapters, Reference reader `reader.md`), the game `game/` (worlds, levels, bosses, labs, mini-games, stars, XP, badges, ranks), the original stand-alone lessons `lessons/` ("Extra labs"), 85 example networks `examples/`, glossary, notes, teacher view.
- Previous usability reviews: `docs/usability/` (read `2026-11-17-intuitiveness-review.md` and the review-A..E headers; don't redo their work, build on it).

## Tools you have

- Source on the host: `/mnt/c/code/BioNet` (read it freely). Don't edit app source during the review phase; write only under `docs/redesign/`.
- **Baseline screenshots** (scripted headless scenes of the current app): `/mnt/c/code/BioNet/.scratch/redesign/shots/baseline/*.png` (view with the Read tool).
- **Drive the real app as a student** on the build server dn1 (it has a built debug binary of the current app):
  ```bash
  ssh dn1 '~/bionet-drive/drive.sh start <N>'            # fresh profile, first-run experience; window 1440x900
  ssh dn1 '~/bionet-drive/drive.sh shot <N> ~/shots/<you>/01.png' && scp -q dn1:shots/<you>/01.png /mnt/c/code/BioNet/.scratch/redesign/shots/<you>/
  ssh dn1 '~/bionet-drive/drive.sh click <N> 700 400'    # also dclick, rclick, move, drag, scroll, type, key, wait, log
  ssh dn1 '~/bionet-drive/drive.sh stop <N>'
  ```
  `drive.sh start` can leave the ssh session open: run it as `timeout 30 ssh dn1 '~/bionet-drive/drive.sh start <N> <tree>'` (the app keeps running after the timeout).
  Your display number: Critic 171, Designer 172, Teacher 173. Never touch other displays. Make `~/shots/<you>` on dn1 first. Screenshots are 1440x900; coordinates are screen pixels. Stop your display when done.
- Never run `cargo` on this host; builds are the coordinator's job.

## Ground rules

- **No permission prompts.** The owner is away; a prompt stalls the night. Never run commands that delete or kill (`rm`, `rmdir`, `kill`, `pkill`, `mv` over a file, `git clean`), and never wrap commands in `bash -c`/`sh -c`. Leave stray files for the end-of-run cleanup. Use plain `ssh dn1 '...'`/`scp` commands and the Write/Edit tools for files.

- Be concrete: name screens, controls, words, files. "Simplify the onboarding" is not a finding; "Welcome asks for a nickname before the student has seen anything move" is.
- Respect what works: deterministic engine, checked lessons, accurate science. The redesign changes the experience, not the science.
- Big changes are allowed (the owner asked for a redesign), including merging or retiring whole subsystems, provided nothing of scientific value is lost (move rather than delete).
