# BioNet student guide

BioNet lets you build small brains out of model neurons and watch them work. You don't need any biology, any maths or the textbook. You learn by doing: you guess what will happen, you build or change something, you run it, and you see.

By the end of the path you will design your own circuits: a reflex, a rhythm, a decision, a memory, a circuit that learns, or something nobody has built before.

**Contents**

1. [Your first five minutes](#1-your-first-five-minutes)
2. [Home](#2-home)
3. [The bench](#3-the-bench)
4. [How a lesson works](#4-how-a-lesson-works)
5. [The path](#5-the-path)
6. [Challenges and your own project](#6-challenges-and-your-own-project)
7. [Building on your own](#7-building-on-your-own)
8. [Lab tools](#8-lab-tools)
9. [The Textbook track](#9-the-textbook-track)
10. [Words you will meet](#10-words-you-will-meet)
11. [Keyboard and mouse](#11-keyboard-and-mouse)
12. [Your data stays on this computer](#12-your-data-stays-on-this-computer)

---

## 1. Your first five minutes

1. Start BioNet. It opens on **Home**.
2. Press **Start** on the big card, "Make your first neuron fire".
3. The bench opens with one neuron in the middle and a card on the left. Turn the **Push** dial up slowly until the neuron lights up. Each time it lights up, that is a **spike**. Fire it slowly and you see each one; a neuron that fires fast glows steadily instead.

That's it: you have made a neuron fire. The card then walks you through the rest of the lesson, one step at a time.

After the first lesson BioNet asks whether you want to keep your progress under a name. You can type a nickname (it doesn't have to be your real name) and, if your teacher gave you one, a class code. You can also skip it.

## 2. Home

Home is where you choose what to do. It always shows one big button: **Start** the first time, then **Continue** with your next lesson.

Below it are five tabs:

- **Path**: the learning path, five stages and an open project (section 5). Each lesson is a row: ✓ done, ● next, ○ not yet. Nothing is locked; you may open any lesson.
- **Challenges**: build puzzles with a clear goal, such as "Build a bell that rings only when both buttons are pressed together". Each shows its goal and level, and **Solved** once you've done it.
- **My networks**: everything you build outside a lesson, saved automatically. Start a new one from **Empty** or from a template. Right-click a network to rename or delete it.
- **Explore**: example networks to look at and remix. Search by plain words.
- **Textbook track**: the full course that follows the textbook *Brain Simulation*. Optional (section 9).

The round avatar button opens your **Profile**, the **Student guide** (this page) and, for teachers, the teacher pages.

## 3. The bench

Everything happens on the bench.

- **Bench bar** (top): **⌂ Home**, where you are ("Spark › 1.1 Make it fire", or "My network: Rhythm maker ✎" to rename), the step dots of a lesson, Undo and Redo, **Run / Pause**, **Step**, the speed, the time, the **Lab tools** switch and **⋯** (more: restart or leave the lesson, show the answer, Go deeper, help, settings).
- **Left column**: during a lesson, the **guide card**. It is the only place with instructions. Outside a lesson it shows the **shelf** of parts.
- **Canvas** (middle): your network. A single neuron is drawn as a cell: its body fills up as its voltage climbs and lights up when it fires (a cell that fires fast glows steadily). Big groups are drawn as dots.
- **Scope** (under the canvas): the spike rows (one row per neuron, a tick for every spike) and the voltage line of the neuron you are listening to. Click any group to listen to one of its neurons.
- **Details** (right): appears when you select a part or a link. The few settings that matter come first, in plain words (Push, Size, Rate, Strength). Everything else is under **More settings**.
- **Coach line** (bottom edge of the canvas): if something in your network can't work, for example a link with no synapses or a neuron that nothing drives, one line says so, with a button that fixes it.

**Run** is one button. The bench bar's Run and the card's Run are the same. Space also runs and pauses.

## 4. How a lesson works

Every lesson takes 5 to 10 minutes and has the same rhythm:

1. **Hook**: something is already on the bench, ready to move.
2. **Build or change**: one action. Turn a dial, drop a part on a dashed outline, or draw a link.
3. **Guess**: a question with two or three answers about what your circuit will do. Guesses never cost anything. Lock in your guess, then press **Run to see**: the card shows what we measured, in words, and a wrong guess just tells you what to look at.
4. **See**: the card tells you where to look on the Scope.
5. **Explain**: what happened, in plain words, and why. Open **Under the hood** for the numbers, code and maths, if you want them.
6. **Make it yours**: a small change with a clear goal, such as "make it fire 20 to 30 times a second".

The card lists each goal as a line, for example "The neuron fires 20 to 30 times a second". Press **Run** to test; each line ticks when it holds, and after the run it says what we measured ("we measured 24 times a second"). The names on the card are the names on the canvas. Stuck? The **hints** come one at a time, and the last one gives the answer. Using hints or **Show the answer** is fine.

On every step where you build, **Complete the circuit** (or Ctrl+Shift+Enter) adds whatever is still missing so you can run it at once; your own parts stay, Undo takes it back, and in a challenge or the project your work says the app completed it and the end card offers **Now try it yourself**.

**Building inside lessons.** Some steps show a dashed outline or a dashed arrow on the canvas. Drag the matching part from the shelf onto the outline, or drag from one part to another to draw the link. The new part gets the right settings by itself.

**Go deeper** (in ⋯ or on the card) opens a reading in the right column, with links to the Textbook track.

When you finish a lesson, the card says what you can now do and offers **Next lesson ▶** and **Remix this ✎**, which copies the lesson's network into My networks for you to play with.

## 5. The path

Each stage takes about one class period.

| Stage | You learn | Lessons | Challenges |
|---|---|---|---|
| **1 Spark**: one neuron | A neuron fills up, fires at a firing line and resets. More push means more spikes, not bigger ones. It leaks, so a weak push never fires it. It has a speed limit. Random input makes it fire irregularly. | Make it fire · Louder means faster · Random rain · The leaky bucket · The speed limit | Metronome · Exactly five · Late bloomer |
| **2 Connect**: neurons talk | A spike crosses a synapse and gives the next neuron a small bump. Many bumps must arrive together. Links excite or inhibit. Timing matters. A volley can hop from group to group. | A message across the gap · Strength in numbers · Excite or inhibit · Timing is everything · Dominoes | Domino 4 · Doorbell · Count to two · Fast drummer · Louder goes first |
| **3 Circuits with a job** | A reflex is a short circuit with a brake on the opposite muscle. Excitation feeding itself runs away; inhibition keeps it calm. Two tiring neurons that inhibit each other take turns. | The knee-jerk · Runaway! · Brakes keep it calm · A beat from a pair | Calm the crowd · Walker · Veto · Attention gate · Knee-jerk · Heartbeat · Under pressure |
| **4 Decide and remember** | A shared referee turns a small difference into a clear winner. A group that excites itself keeps firing after the cue: a memory. Inhibition can switch it off. | The referee · Close race, clear winner · A memory that keeps itself going · The on/off switch | Referee · Underdog · Light switch · Remember the winner |
| **5 Learn** | A link grows when its sender fires just before the listener and shrinks when it fires just after. So a neuron learns which inputs predict its firing. | Fire together, wire together · Before or after? · Finding the pattern · Teach a reflex (Pavlov's bell) | Pavlov's bell · Pattern detective |
| **Your own network** | Design, build, test and explain a circuit of your own. | | |

## 6. Challenges and your own project

A **challenge** gives you a goal and some fixed parts, and you build the rest. Some start from an empty bench ("Walker: build two neurons that take turns"). The shelf shows only the parts you need; other parts are greyed with "Not needed in this lesson". After you solve it, write two sentences in **Explain it**: how does your circuit work?

**Your own network** is the last step of the path. Pick a job you can say in one sentence (a creature that turns toward light, a heartbeat that speeds up when scared, a rock-paper-scissors chooser, or your own idea), then:

1. write what your circuit does,
2. plan it: list your groups and your links before you build,
3. build it and run it (it must have at least two linked neurons, and something must fire),
4. explain how it works using at least three course words,
5. test one prediction: "I predict that if I change X, then Y will happen, because Z",
6. write what surprised you and what you would add next.

Go deeper on the project card shows the rubric your teacher may use. When you are done, press **Hand in my work** (section 12).

## 7. Building on your own

Open the bench from Home (**Open the bench and build**, or **My networks → Empty**).

**The shelf**

| Part | What it is |
|---|---|
| **Neuron** | One model neuron. Give it a **Push** in Details to make it fire. |
| **Tiring neuron** | A neuron that gets a little tired with every spike, so it slows down. Use it for rhythms. |
| **Random spikes** | Spikes at random moments: input from many other neurons. **Starts at** and **Stops at** in Details time it, like a cue. |
| **Steady beat** | Spikes like a clock. You meet it in lesson 2.5 as the pacemaker. |
| **One spike** | Exactly one spike at a time you choose (its **When**), like pressing a button. You use two of them in lesson 2.4. |
| **Excite**, **Inhibit**, **Learn** | The kind of link you draw next. Inhibit works like a brake. A Learn link is drawn dashed; it starts weak and grows when its spikes help the next cell fire. While it runs, its wire gets thicker and its label says how it changed ("Learn · 0.3 → 2.4 nS"). |

**More parts** opens the full library of 68 components (some need the full engine). Search the shelf with plain words: "one spike", "brake", "take turns", "rhythm".

**Building**: click or drag a part onto the canvas. Drag from one part to another to draw a link of the chosen kind. Select a link to switch it between **Excite**, **Inhibit** and **Learn** and set its **Strength**. New links start with a strength that works for their size: one neuron linked to one neuron fires it, one to many still works. Select a neuron and set its **Size** in Details to make it a group.

**Measuring**: once the network runs, every group shows how often its cells fire, in spikes a second ("12 /s", over the last second). If your circuit does not do its job, **Circuit not doing its job? A checklist** in the Coach's place (and on the card of every build challenge and the project) opens **When your circuit doesn't work**: nothing fires, everything fires flat out, a link does nothing, a Learn link works before training.

Your networks save themselves into **My networks** a few seconds after every change. There is no save dialog.

## 8. Lab tools

The **Lab tools** switch in the bench bar turns on the researcher's tools: protocols (timed changes during a run), parameter sweeps, instruments (phase plane, f-I curve and more), the run log, export, the engine and random seed, the full menus and the status bar. Turn it off again for the simple bench. You don't need Lab tools for any lesson on the path.

## 9. The Textbook track

The Textbook track is the full 78-lesson course that follows *Brain Simulation* (A. S. Maida) chapter by chapter, with the equations, numerical methods and figure re-creations. It is optional. Many path lessons link to it from **Go deeper** ("Textbook lesson 2.5"). Most of its lessons from Unit 2 onward need the full engine, which the standard installer includes.

## 10. Words you will meet

Under each card, **Key words** shows the new words as small chips: hover one to see what it means. Hover a dial's unit (pA, nS, ms) to see what the unit means. The most important ones:

| Word | Meaning |
|---|---|
| **spike** | A tiny, brief electric pulse. Neurons talk in spikes. |
| **voltage** | A neuron's electrical level. It climbs as the neuron fills with charge. |
| **firing line** (threshold) | The voltage at which a neuron fires a spike. |
| **push** | A steady current fed into a neuron, counted in pA (picoamperes, a tiny unit of current). |
| **leak** | Charge trickling out of the neuron. It stops a weak push from ever firing it. |
| **synapse** | The tiny gap where a link passes a spike to the next neuron as a small bump. A link's strength is counted in nS. |
| **mV, ms** | Millivolts (a neuron's voltage moves by a few tens of mV) and milliseconds (a spike lasts about 1 ms). |
| **excite / inhibit** | A link that pushes the listener's voltage up, or down like a brake. |
| **volley** | Many neurons of a group firing together. |
| **tiring neuron** | A neuron that slows down as it keeps firing (adaptation). |
| **Learn link** | A link that grows when its sender fires just before its listener (STDP). |

## 11. Keyboard and mouse

| Action | How |
|---|---|
| Run / pause | Space, or Run in the bench bar |
| One time step | Step, or the `.` key |
| Undo / redo | Ctrl+Z / Ctrl+Y |
| Move around the canvas | Drag the empty background with the right mouse button |
| Zoom | Mouse wheel |
| Listen to a neuron | Click its group |
| Fit everything in view | F |
| Delete the selection | Delete or Backspace |
| Close Details or a drawer | Esc, or click the empty canvas |
| Network actions (add, select, probe, connect) | Ctrl+K |
| All keys and mouse gestures | F1 |

## 12. Your data stays on this computer

BioNet makes no network connections: no account, no cloud, no tracking. Your progress lives in your profile on this computer, and your networks in **My networks** (your Documents folder, `BioNet`). To hand in a challenge or your project, press **Hand in my work** on its end card (or on its card on Home) and tell your teacher. The file is saved in `Documents\BioNet\Hand-ins`. To move your progress to another computer, use **Export my progress** in your Profile.
