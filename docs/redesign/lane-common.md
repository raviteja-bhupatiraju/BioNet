# Instructions common to every implementation lane

You are one of five implementation lanes (engine, shell, home, canvas, content) building the BioNet redesign overnight. The owner is away; nobody can answer questions. Make sensible decisions, record notable ones in your lane notes, and keep going.

## Read first
1. `/mnt/c/code/BioNet/docs/redesign/00-brief.md` — the goal.
2. `/mnt/c/code/BioNet/docs/redesign/decisions.md` — rulings D1–D14 (binding).
3. `/mnt/c/code/BioNet/docs/redesign/spec.md` — what to build, lane ownership, the shared contracts (§4 lesson format extensions, §4.4 path manifest).
4. The design sources the spec points to for your area.

## Where the code is
- Your worktree lives on the build server dn1 at `~/code/BioNet-rd-<lane>` (git branch `<lane>`). It is mounted on this host at `/home/main/dn1code/BioNet-rd-<lane>`: use Read/Edit/Write/Grep/Glob on that path. **Do not edit `/mnt/c/code/BioNet`** (the host original) except your notes file under `docs/redesign/lanes/`.
- Run git, cargo and tests **on dn1 over ssh**, never on this host. The dn1 login shell is fish, so send scripts with a heredoc:
  ```bash
  ssh dn1 'bash -s' <<'EOF'
  source ~/rs-env.sh
  cd ~/code/BioNet-rd-<lane>
  export CARGO_TARGET_DIR=~/code/targets/BioNet-rd-<lane> PATH=$HOME/tools/nextest:$PATH
  cargo check --workspace --all-targets --message-format=short 2>&1 | grep -E '^(error|warning: unused)|error\[' | head -40
  EOF
  ```
  Targeted tests: `cargo nextest run -p <crate> <filter>`. Run the full suite (`cargo nextest run --workspace --no-fail-fast`) once your batch is done; baseline is 932 pass. Summarize failures, never paste full logs. Don't start a second heavy cargo command while one runs in your lane.
- Julia engine on dn1: `~/.juliaup/bin/julia` (set `BIONET_JULIA` to it if a test needs Julia). The built-in engine `bionet-ref` needs nothing.
- To see the real app: build `cargo build -p bionet-app -p bionet-codegen-julia` in your worktree, then drive it with `~/bionet-drive/drive.sh` (see `00-brief.md`; it runs `~/code/<tree>/target/debug/bionet-app`, so for your lane copy the binary there first or symlink: `mkdir -p ~/code/BioNet-rd-<lane>/target/debug && ln -sf $CARGO_TARGET_DIR/debug/bionet-app ~/code/BioNet-rd-<lane>/target/debug/` then `drive.sh start <N> BioNet-rd-<lane>`). Your display number is given in your task. Headless screenshot scenes: `bionet-app --headless --shot <name>|all --out-dir DIR`. Copy screenshots to `/mnt/c/code/BioNet/.scratch/redesign/shots/<lane>/` and look at them with Read: **look at what you built**.

## Rules
- **No permission prompts** (the owner is away and a prompt stalls everything): never run `rm`, `rmdir`, `kill`, `pkill`, `git clean`, `git reset --hard`, `mv` over an existing file, and never wrap commands in `bash -c`/`sh -c` locally. Remote scripts via `ssh dn1 'bash -s' <<'EOF'` are fine. To drop a file from the code, `git rm` it inside the dn1 script. Prefer the Edit/Write tools on the mounted path for file changes.
- Commit on your branch often, with clear messages (`git add -A && git commit -m "<lane>: …"` inside the dn1 script). The coordinator merges branches into `main`; when told, run `git merge main` and fix conflicts in your files.
- Stay in your owned files (spec §2). If you must touch another lane's file, keep it minimal and mention it in the commit message.
- Code style: idiomatic Rust matching the surrounding code; small functions; no dead code; keep comments rare and useful. Keep all tests green; update screenshot-test expected texts that your change intentionally alters (don't delete tests). Add tests for new behaviour.
- Keep a short lane log at `/mnt/c/code/BioNet/docs/redesign/lanes/<lane>.md` (what's done, decisions, what's left, known issues). Update it at each milestone.
- When finished (or if you get truly blocked), reply with a concise summary: what's done (commits), what's verified (tests, screenshots), what's left.
