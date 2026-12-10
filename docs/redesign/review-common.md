# Review round instructions (common)

You review the **redesigned** BioNet, built overnight from `docs/redesign/spec.md` by five implementation lanes. Read first: `docs/redesign/00-brief.md` (goal, drive tool, ground rules — no rm/kill/bash -c), `docs/redesign/decisions.md`, `docs/redesign/spec.md`, and the lane logs `docs/redesign/lanes/*.md` (what was built, known gaps). The round-1 analyses in `docs/redesign/{critic,designer,teacher}/` are the reasoning behind the redesign.

The app to drive is a frozen snapshot on dn1: tree name given in your task (e.g. `BioNet-review1`). Start it with
`timeout 30 ssh dn1 '~/bionet-drive/drive.sh start <N> <tree>'` (fresh profile = first launch), then `shot`, `click`, `type`, `key`, `drag`, `scroll`, `move`, `wait`, `log`, `stop` as in the brief. Copy screenshots to `/mnt/c/code/BioNet/.scratch/redesign/shots/<your folder>/` and look at them with Read. To test other window sizes: `ssh dn1 'DISPLAY=:<N> xdotool search --onlyvisible --name BioNet windowsize 1180 800'`.

The source of that snapshot is readable at `/home/main/dn1code/<tree>/` (read-only for you: do not edit code).

Write your report where your task says. Format:
1. Verdict in 5 lines: how close is this to the goal (a bright 16-year-old alone, no book, learns fast, never lost, ends up designing their own networks; a teacher can teach with it)?
2. Findings, ranked by damage to the goal. Each: **ID**, title, evidence (screenshot file / file:line), who it hurts, the concrete fix (what to change, where), size S/M/L, and which lane owns it (engine, shell, home, canvas, content).
3. What is now good and must not regress.

Be concrete and blunt; no filler. Spend real effort driving the app (at least 40 interactions). Stop your display when done. When finished, reply with a 10-line summary and your report path.
