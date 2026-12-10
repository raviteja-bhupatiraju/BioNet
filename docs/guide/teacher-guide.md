# BioNet teacher guide

BioNet teaches how brains compute by letting students build small networks of model neurons. The main **Path** is written for a bright 14 to 18 year old with no neuroscience and no textbook: five short stages of four or five lessons each, then an open design project. The full 78-lesson course that follows the textbook *Brain Simulation* (A. S. Maida) is still there as the optional **Textbook track**.

BioNet runs entirely on the local computer. It has no accounts, no server and no network traffic.

**Contents**

1. [A nine-period unit](#1-a-nine-period-unit)
2. [What students learn in each stage](#2-what-students-learn-in-each-stage)
3. [What to project](#3-what-to-project)
4. [Checking understanding](#4-checking-understanding)
   - [4b. When a pair is stuck](#4b-when-a-pair-is-stuck)
5. [Grading the open project](#5-grading-the-open-project)
6. [The teacher view](#6-the-teacher-view)
7. [The Textbook track and the book](#7-the-textbook-track-and-the-book)
8. [Privacy](#8-privacy)
9. [Appendix: classroom setup](#9-appendix-classroom-setup)

---

## 1. A nine-period unit

Students work in pairs: a **driver** at the mouse and a **navigator** who reads the card and asks "what do we predict?". They swap at every lesson. Each period opens with a 5-minute warm-up (one wrong guess from last time, from the Misconceptions tab) and ends with a 5-minute exit ticket.

| Period | Lessons | Close |
|---|---|---|
| 1 | 1.1–1.3 | – |
| 2 | 1.4–1.5 | Challenge **Metronome** |
| 3 | 2.1–2.3 | – |
| 4 | 2.4–2.5 | Challenge **Domino 4** |
| 5 | 3.1–3.4 | **Calm the crowd** (homework or fast pairs) |
| 6 | 4.1–4.4 | – |
| 7 | Challenge **Remember the winner**, then 5.1–5.2 | – |
| 8 | 5.3–5.4 | Challenge **Pavlov's bell**; project brief, *My circuit does*, *Plan it* |
| 9 | Project build, test, explain | Gallery walk: each pair projects its bench and explains it in 60 seconds; peers ask one "what if?" |

With eight periods, set Remember the winner as homework after period 6. With six, also make 1.5, 2.4, 3.2 and 4.2 optional, and say so to the class.

Remember the winner is Stage 4's challenge on Home (the one the stage card shows and counts). It joins the referee of 4.1 and the memory of 4.3 into one circuit: the template for most projects, and the rubric's Design level 3 ("combines two circuits from the path").

In period 1, project lesson 1.1's first step and let the class predict by show of fingers (1, 2 or 3) what the voltage line will do.

Lessons take 5 to 10 minutes each; Home shows the minutes on each row. Fast pairs take the extra challenges on Home → **Challenges** (Exactly five, Late bloomer, Doorbell, Count to two, Fast drummer, Louder goes first, Walker, Veto, Attention gate, Knee-jerk, Heartbeat, Under pressure, Referee, Light switch, Underdog, Pattern detective).

**Ground rules you can promise students**

- Predictions never cost anything. There are no stars, XP, ranks or streaks on the path.
- Hints and **Show the answer** are allowed. A lesson is done when its steps are done.
- Every build step has **Complete the circuit** (Ctrl+Shift+Enter), which builds the missing parts so the circuit runs (handy for demos and testing); a challenge or project completed this way says **Completed by the app** in the Teacher view and in the hand-in file (`completed_by_app`).
- Nothing is locked. A student who misses a period opens Home → **Continue**.

## 2. What students learn in each stage

| Stage | By the end, a student can say | Key moments |
|---|---|---|
| 1 Spark | "A neuron fills up with charge, fires a spike at a firing line and resets. A stronger push makes it fire more often, not harder. It leaks, so a weak push never fires it. It has a speed limit. Random input makes it fire irregularly." | Students add a neuron in 1.2, and add an input and draw a link in 1.3. |
| 2 Connect | "A spike crosses a synapse and gives the next cell a small bump, up or down. One bump is too small, so many must arrive together. Timing matters. A volley can hop from group to group." | Students draw every link themselves, and use the **One spike** and **Steady beat** parts in 2.4 and 2.5. |
| 3 Circuits with a job | "A reflex is a short wire from sensor to muscle, with a brake on the opposite muscle. Excitation feeding itself runs away; inhibition keeps a crowd calm. Two tiring neurons that inhibit each other take turns, and that makes a rhythm." | Students add the inhibitory neuron of the knee-jerk and the brakes of a runaway crowd. |
| 4 Decide and remember | "A shared inhibitory referee turns a small difference into a clear winner. A group that excites itself keeps firing after the cue is gone: a memory. Inhibition can switch it off." | The sweets analogy in 4.2 is the one to discuss in class. |
| 5 Learn | "A synapse grows when the sender fires just before the receiver and shrinks when it fires just after. So a neuron learns which inputs predict its firing. With that I can teach a circuit a new reflex." | Pavlov's bell, built and trained in 5.4. |

Every lesson follows the same template: **hook → build or change → guess → run and see → explain → make it yours**. Students always build the new part *before* they guess what it will do; the guess card then runs the circuit and shows what was measured, in words. Each card has at most 250 words and no equations. The maths is in a collapsed **Under the hood** box and in **Go deeper**, which links to the matching Textbook lessons. Each lesson names one typical misconception and is built to confront it.

Every lesson, challenge and the project runs on BioNet's built-in engine, so the whole path works on any machine, with or without the full (Julia) engine.

## 3. What to project

- **The hook and the guess of the lesson you start with.** Open the lesson on the teacher machine, read the guess aloud, take a vote (A, B, C), then press Run.
- **Students' benches** during the gallery walk.
- **The Misconceptions tab** of the teacher view (section 6): "7 of you still think a stronger push makes a bigger spike." Re-run that lesson's key step on the projector.

- **The measuring tools**, once, before the first free build (period 2's challenge). In every free build, challenge and the project:
  - each group shows how often its cells fire, in spikes a second ("12 /s", over the last second of the run);
  - **Random spikes** has **Starts at** and **Stops at** in Details (a cue that starts and stops), and a **One spike** has its **When**;
  - **Circuit not doing its job? A checklist**, in the Coach's place on the canvas and on the card of every free build, opens **When your circuit doesn't work** (see 4b).

For projection, turn on **Projector mode** (avatar menu on Home → For teachers → Projector mode): light theme and 1.35× text. Turn it off to restore your settings.

## 4. Checking understanding

- **Exit ticket** each period: one predict-and-explain item. Example: "Neuron X gets twice the push. Draw its voltage line next to the old one." Each lesson's "In your own words" step is a ready-made exit question.
- **Challenge log**: did the pair solve the stage challenge, and what did they write in **Explain it**? Their two sentences are the best evidence of understanding; the app never grades them.
- **Never grade predictions.** Use wrong guesses to diagnose. They feed the Misconceptions tab.

Suggested weighting for a unit grade: challenges 30 % (solved, with an explanation), exit tickets 20 %, open project 50 %.

## 4b. When a pair is stuck

First send them to the hints (each challenge has three, and they lead to a pass) and to **When your circuit doesn't work**, the checklist card students open from the Coach's place or the challenge card:

| What they see | What to do |
|---|---|
| Nothing fires | Give it a push, or a stronger link. |
| Everything fires flat out | Add brakes (Inhibit links). |
| A link does nothing | Make it stronger, or use more sender cells. |
| A Learn link already works before training | Start it weaker. |

"Change one thing at a time and run again." If they are still stuck, this is the key move and the number for each path challenge (link strengths in nS, pushes in pA, as Details shows them):

| Challenge | Key move | Number |
|---|---|---|
| Metronome | More push | About 375 (355 to 395 passes) |
| Exactly five | Push for 25 a second | About 235 (228 to 245) |
| Late bloomer | Just above the smallest push that fires (187.5) | About 189 |
| Domino 4 | Two groups of 20 between Start and End, linked in a line | Links about 1.5 to 2 |
| Doorbell | Both buttons to the bell, each link weak, so one press alone is not enough | About 6 on each link |
| Count to two | Tap → output, weak enough that one tap stays below the firing line, strong enough that two taps 20 ms apart add up | About 18 (16 to 20 passes; the shelf's 25 fires on one tap) |
| Fast drummer | Drum → output, so weak that one beat does nothing; fast beats pile up, slow ones fade | About 17 (14 to 20 passes) |
| Louder goes first | Loud drum to ear A, soft drum to ear B | Shelf strengths work |
| Calm the crowd | 100 brakes; crowd → brakes, brakes → crowd Inhibit; Input → brakes; brakes inhibit themselves | Input → brakes about 1 |
| Walker | Two Tiring neurons, each inhibits the other; one push a little smaller | Pushes about 400 and 380 |
| Veto | Veto → output, Inhibit | Make it stronger if spikes get through |
| Attention gate | Message → output and attention → output; the message link weaker, so the message alone stays below the firing line | Message link about 1 (0.5 to 1), attention at the shelf's 1.5 |
| Knee-jerk | Sensors → front muscle; sensors → middle neuron → back muscle, Inhibit | Shelf strengths work |
| Heartbeat | Vagus → heart, Inhibit, gentler than the shelf's (which almost stops the heart) | About 3.5 (3 to 4 passes) |
| Under pressure | Stronger brakes (the input is fixed) | Brake strength about 6 |
| Remember the winner | A loop on each choice (drag from its dot onto its own input) | Shelf loops work (0.15); 0.12 to 0.3 passes. A holds at about 45 a second |
| Referee | 10 referee cells; each choice → referee, referee → each choice Inhibit | Inhibit about 4 if C still fires |
| Light switch | A loop on the memory; an eraser of about 10 neurons: OFF → eraser, eraser → memory Inhibit (the brake is given) | Shelf strengths work; the memory holds at about 45 a second |
| Underdog | A relay: a Neuron group of 20, Input C → relay → Choice C (the links already there stay as they are) | Input C → relay about 10, relay → C about 4 |
| Pavlov's bell | Food → drool, Excite; bell → drool, Learn | Food link about 25; the Learn link starts at 0.3 |
| Pattern detective | A Learn link from each input to the listener; nothing else, the hum trains them | Shelf Learn links work (rated Hard: the thinking is in *Explain it*) |

The path's memories hold on at about 45 spikes a second, as real memory cells do (20 to 50): a loop drawn on the canvas gets slow links (each push lasts about 80 ms, like the slow receptors memory cells use), and a brake holds the group down (the brake group in 4.3, 4.4 and Light switch, the referee in Remember the winner). In 4.3 the loop passes from about 0.12 (hint: 0.15); in 4.4 the eraser from about 0.5 (hint: 3). A loop with no brake still fires a few hundred times a second, for example in a project; the Coach says so in a neutral note ("A memory loop keeps … firing very fast") and suggests a small brake group.

## 5. Grading the open project

The brief: "Design a small brain circuit that does one job you can describe in a sentence. Build it, test it, and explain it." Starting ideas are on the project card (a creature that turns toward light, a heartbeat that speeds up when scared, a two-note melody, a rock-paper-scissors chooser, a circuit that remembers the last of two buttons, a trainable reflex, a change detector).

In *Plan it* the student picks what the circuit will do from a short list (take turns, fire only when two inputs arrive together, keep a rhythm with no beat coming in, remember a short cue, pass a wave down a chain, silence a group with a brake, learn a pairing), and the app tests their own circuit for exactly that behaviour; under the goal it says what is still missing. "Something else" is for a job outside the list: the app then only checks that two neurons are linked and something fires, and the student compares the observed output with the test they wrote in Plan it. You can review that evidence on the design sheet. The app collects the design sheet: *My circuit does*, *Plan it* (the groups and links, before building), *How it works* (with at least three course words), *Test a prediction*, *What next*. *Test a prediction* has its own **Run the experiment (4000 ms)** button: it runs the student's circuit for a fixed 4 seconds and then says each group's rate ("Someone home: 333 times a second at the end of the run"), so the number before and the number after a change come from the same experiment. The rubric is on the project's Go deeper page:

| | 1 | 2 | 3 | 4 |
|---|---|---|---|---|
| **Works** | Doesn't run or does nothing | Runs; the job is unclear | Clearly does the job | Still works when the input changes by a quarter or the seed changes |
| **Explains** | Says what happens | Names the parts | Explains how, with the right words | Explains why each part is needed |
| **Tests** | No test | Changes something, no prediction | Predicts, tests and compares | Tests two predictions, one of which failed, and explains why |
| **Design** | Copy of an example | Example with a tweak | Combines two circuits from the path | A new idea, or an elegant minimal design |

16 points; 12 meets expectations. Students press **Hand in my work** on the project's end card (or on its card on Home). This writes one file to `Documents\BioNet\Hand-ins\` with their network as it was when their design last passed (and, if they changed it while testing a prediction, the changed one too), the behaviour they picked, the design sheet, checks and hints used. Collect that folder from each computer and open it in the teacher view's **Hand-ins** tab.

## 6. The teacher view

Open it from Home: **I'm a teacher**, or the avatar menu → **Teacher view (class progress)**. The first time, you choose a PIN of 4 to 8 digits. In BioNet's words: "This PIN keeps students out of teacher settings by accident. It is not strong security."

- **Class**: one row per profile on this computer, plus every imported student file. Type a class code to filter. A student who never added a name shows as "Me (no name yet)": ask every student to press **Add my name** (avatar menu) on day 1, so their progress shows by name.
- **Misconceptions**: per lesson, how many students still hold its misconception, with the correct view. A wrong guess puts the misconception into the student's review; it leaves once they get it right a few times.
- **Hand-ins**: **Open hand-in files…** reads the `.handin.json` files students make with **Hand in my work** (challenges and the open project). The table shows each student, the work, the date, checks passed and answers written. Click a row to read the student's explanation and checks; **Open the network** puts the student's circuit on your bench, with their layout, ready to run on the projector. It is the design as it last passed its check. If the student changed it in *Test a prediction*, the changed circuit is in the same file too (`network_after_test`), and it is what the student sees when they reopen their own work.
- **Export / import**: **Choose student files…** imports the `<nickname>-<date>.bionet-progress.json` files students make with **Export my progress** in their Profile. **Export class CSV**, **Export summary CSV** and **Export class JSON** write files to the folder shown. The CSV columns include `preds_right_first` / `preds_total` (diagnostic only), `review_right_30d` and `open_misconceptions`. **Export path progress CSV** writes one row per student and path lesson (`class_code, profile_id, nickname, stage, lesson_id, title, kind, done`).
- **Class settings**: class-wide options for every profile on this computer, including **Highlight stage**, which marks one stage card "Today in class" on every student's Home.

**Profiles on shared machines.** The first start makes a profile silently; after lesson 1.1 the student may give it a nickname (not necessarily a real name) and a class code. Profiles are not password protected. `bionet-app.exe --profile <id>` on a desktop shortcut opens a given profile. To move a student between machines, they export their progress and you import it, or you copy their folder under `%APPDATA%\BioNet\profiles\`.

## 7. The Textbook track and the book

The Textbook track (Home → **Textbook track**) is the original course: 8 units and 78 lessons that follow *Brain Simulation* chapter by chapter, with book figures re-created live, equations, numerical methods and errata. Path lessons link to it from **Go deeper**. It suits a second unit, an advanced class, or students who finish the path early.

| Unit | Book part (pages) | Lessons | Full engine needed |
|---|---|---|---|
| 0 Welcome | Preface (7–8) | 1 | no |
| 1 The Brain as Computer | Ch. 1 (11–40) | 7 | 1 of 7 |
| 2 Idealized Spiking Neurons | Ch. 2 (41–74) | 13 | 7 of 13 |
| 3 Idealized Synapses | Ch. 3 (75–117) | 17 | 11 of 17 |
| 4 Conductance Models (Hodgkin-Huxley) | Ch. 4 (119–143) | 8 | all |
| 5 Dendritic and Axonal Cables | Ch. 5 (145–202) | 13 | all |
| 6 An Isolated Biological Neuron | Ch. 6 (203–251) | 10 | all |
| 7 Dynamical Systems Models of Spiking | Ch. 7 (253–280) | 9 | all |

The coverage table (`tutorial/coverage.json`) maps all 154 book sections, 53 equation groups, 114 figures and 10 tables to lessons. A good bridge from the path into Units 4 to 7 is the lesson on the story of the action potential (Unit 4) and the FitzHugh-Nagumo excitability lesson (Unit 7).

**Lab tools.** Students who want more than the lessons offer (sweeps, phase planes, f-I curves, protocols, export) turn on the **Lab tools** switch in the bench bar. No path lesson needs it.

## 8. Privacy

- BioNet makes **no network connections**: no telemetry, no account, no cloud storage.
- Data stays on the computer: `%APPDATA%\BioNet` (settings, profiles, imported student files) and `Documents\BioNet` (My networks, exports).
- Student exports contain only the nickname, avatar, class code and learning progress. Notes and reflections are included only if the student ticks **Include my notes and reflections**.
- To clear a machine completely, delete `%APPDATA%\BioNet`.

## 9. Appendix: classroom setup

1. **Install** `BioNet-Setup-<version>.exe` on every machine. The whole path runs on the built-in engine. The standard installer also bundles the full (Julia) engine, which most Textbook-track lessons from Unit 2 onward need. See [Install and troubleshooting](install-and-troubleshooting.md).
2. **Start BioNet once per machine** before the first lesson. The full engine warms up in the background; path lessons never wait for it.
3. Optional: choose a **class code** (up to 12 letters, digits or `-`, for example `7B-2026`). Students type it on the name card after lesson 1.1. It filters the class table.
4. Hardware: any Windows 10/11 x64 PC. 1280 × 800 or larger is best; the bench adapts down to 900 pixels wide.
