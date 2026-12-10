# BioNet Analyze workspace guide

This guide is for using BioNet as a research workbench: getting recorded data out of the app, running the same
network again from the command line, and keeping track of how each result was made. Switch to the **Analyze**
workspace (View > Workspace > Analyze, or `Ctrl+3`) to see the research tools by default. Every tool is also in
the menus of the other workspaces.

The left **Toolbox** adds component types to your network. Select a type, then use **Add to canvas**; choose **Use for new links** for a synapse, or **Add electrode…** for a current electrode. Selecting a type alone does not create an object. See the [student guide's Toolbox walkthrough](student-guide.md#toolbox).

On the right, **Properties** edits the selected group or connection. Use its object chooser to select an existing object by name and number. **Setup**, **Sweep** and **Log** hold experiment controls; **Component help** explains models and parameters. **View → Panels → Properties and help** restores a hidden right panel.

![Analyze workspace: Toolbox on the left and Properties, Setup, Sweep, Log and Component help on the right](img/analyze-workspace.png)

## Export

**File > Export** saves what you recorded, or the network itself, in files that other programs can read. There are
six kinds:

| Menu entry | What you get | Default file name |
|---|---|---|
| Spikes as CSV… (`Ctrl+E`) | One row per spike | `<name>.spikes.csv` |
| Traces as CSV… | One row per time step, one column per recorded neuron | `<name>.traces.csv` |
| Run result for the command-line tool (JSON)… | Spikes and traces in the `bionet-result/1` format | `<name>.result.json` |
| Batch-run file for the command-line tool… | The network as a `bionet-run/1` file | `<name>.input.json` |
| Sweep file for the command-line tool… | A `bionet-sweep/1` file (many runs with different settings) | `<name>.sweep.json` |
| Sweep results as CSV… | The Sweep tab's result table | `<name>.sweep.csv` |

The Sweep tab's **Export CSV** and **Export for the command-line tool** buttons open the same export window, with
the same folder rule and the same question before a file is replaced.

`<name>` is the file name of your saved network (without `.bionet.json`), and the file goes next to it. A network
that was never saved uses its title and goes into the `exports` folder inside your networks folder.

### Choosing where to save

The export window shows the full path of the file. You can type any folder and file name there. Three buttons
under the field change only the folder and keep the file name:

- **Next to the network**: the folder of the saved network file.
- **Exports folder**: the `exports` folder inside your networks folder.
- **Choose folder…**: a small folder browser inside the window. Click a folder to go into it, **Up one folder** to
  go back, and **Use this folder** to put the file there. (BioNet has no system file dialog; to save on another
  drive, type the path.)

A folder that does not exist yet is created. Press **Export** (or Enter). If the file already exists, BioNet asks
first and the button changes to **Replace**.

After saving, the window shows where the file went, with **Open folder** (opens the folder in your file manager)
and **Copy path**.

If there is nothing to export, BioNet tells you why instead of opening the window:

- "the network is empty": add a group first.
- "Nothing recorded yet": build and run the network, then export.
- "No traces recorded": click a neuron so that its trace is recorded, then run again.
- "Nothing to export yet" (sweep results): press **Run sweep** in the Sweep tab first.

### The CSV files

The CSV files use exactly the layout of `bionet-cli export`, so the same analysis script works on data from the app
and from the command line.

**Spikes** (`pop,neuron,step,t_ms`):

```
pop,neuron,step,t_ms
input,0,3,0.30000000000000004
input,1,3,0.30000000000000004
e,2,5,0.5
```

- `pop` is the group's id in the saved file (for example `input` or `e`), not the internal engine name.
- `neuron` counts from 0 inside the group.
- `step` is the simulation step; `t_ms` is `step × time step` in milliseconds. Numbers are written so that reading
  them back gives exactly the same value, which is why you sometimes see long decimals like `0.30000000000000004`.
- Rows are grouped by group (in the order of the network), then sorted by step and neuron.

**Traces** (wide layout, `step,t_ms,<group>.<state>[<neuron>],…`):

```
step,t_ms,e.v[0],e.v[3]
1,0.1,-64.9,-70.25
2,0.2,-64.8,-70.25
```

- Each recorded neuron is one column. `e.v[3]` is the state `v` (membrane voltage, in mV) of neuron 3 of group `e`.
- There is one row per recorded step.
- A group has one set of columns: the neurons recorded at the same steps as the one you recorded most recently.
  If you changed which neurons were recorded during the run, the older ones are left out, and the export window
  says how many. To get them all, pick the neurons first and then run from the start.

Load them in Python with `pandas.read_csv("my_net.spikes.csv")`, or in any spreadsheet program.

### The run result

**Run result** writes one JSON file in the `bionet-result/1` format that `bionet-cli run` also writes. It holds the
spikes, the traces, the seed, the time step, the number of steps, and two fingerprints:

- `input_hash`: a fingerprint of the network (the batch-run file below).
- `content_hash`: a fingerprint of the recorded data.

`bionet-cli export my_net.result.json --spikes s.csv --probes t.csv` turns it into the same CSV files as above.

### Running the network from the command line

`bionet-cli` is BioNet's command-line tool. It is installed in the BioNet folder (the folder of the program, the
one that contains `engine-julia`). You type its commands in a **terminal window** (PowerShell on Windows), not in
BioNet:

1. Open the BioNet folder in File Explorer, type `powershell` in the address bar and press Enter. A terminal opens
   in that folder.
2. Paste the command from the export window (**Copy command**). In PowerShell, type `.\` in front of `bionet-cli`.
3. Press Enter. The window told you which files the command writes; the paths in the command are full paths, so
   the files land next to the exported file, wherever the terminal is.

The export window says all of this after it saves a command-line file, and **Copy folder path** copies the BioNet
folder. When BioNet cannot find its full engine, the window says so: add `--mock` at the end of the command to
check the file without running a simulation.

**Batch-run file** saves the network in the `bionet-run/1` format: the groups and links (with the ids of the saved
file), the components they use, the timed changes of the Setup tab, and the neurons you are recording. After
saving, the window shows the exact command to run it:

```
bionet-cli run C:\Users\me\Documents\BioNet\my_net.input.json --steps 10000 --out C:\Users\me\Documents\BioNet\my_net.result.json
```

- `--steps` is the duration divided by the time step (1000 ms at a time step of 0.1 ms gives 10000 steps).
- This is how you run long simulations, many runs in a row, or runs on a cluster: copy the input file and the
  command, nothing else is needed.

**Sweep file** saves a `bionet-sweep/1` file: the same network plus a list of settings to vary. It is the same file
as **Export for the command-line tool** in the Sweep tab, so set up the group, the parameter and its range there
first (an untouched tab sweeps the input current of the first group that has one). If the tab cannot describe a
sweep of this network, the file repeats the run with 5 different seeds instead, which shows how much a result
depends on chance. The window shows the command:

```
bionet-cli sweep C:\Users\me\Documents\BioNet\my_net.sweep.json --out C:\Users\me\Documents\BioNet\my_net.summary.json --csv C:\Users\me\Documents\BioNet\my_net.summary.csv --jobs 4
```

`--jobs` is the Sweep tab's **Parallel runs**: how many simulations run at the same time. Use about as many as your
computer has cores.

### The run details file (`.run.json`)

Every export also writes a small file next to it with the same name and the ending `.run.json` (for example
`my_net.spikes.run.json`). Keep it with your data: it records how the data was made.

| Field | Meaning |
|---|---|
| `file`, `kind` | Which export this belongs to (`spikes_csv`, `traces_csv`, `run_result`, `run_input`, `sweep_spec` or `sweep_csv`) |
| `app_version` | BioNet version |
| `engine`, `engine_version`, `backend` | Simulation engine (`bionet-ref` is the built-in engine, `bionet-julia` the full engine), its version, and the compute device setting (`auto`, `cpu`, `gpu`) |
| `title` | Network title |
| `seed`, `dt_ms` | Random seed and time step (ms) |
| `steps`, `t_ms` | How far the run got (last recorded step and its time) |
| `document_hash` | Fingerprint of the saved network: same hash, same network |
| `input_hash` | Fingerprint of the batch-run file (run input and run result) |
| `neurons`, `synapses`, `bytes` | Network size reported by the engine at the last build |
| `timestamp` | When the export was made (UTC) |
| `truncated`, `spikes_dropped`, `samples_dropped` | Whether old data was dropped from memory (see below) |
| `cli_command` | The bionet-cli command (batch-run file and sweep file) |

### When the history is full

BioNet keeps at most 2 million spikes and 200,000 samples per recorded neuron in memory. In long or busy runs the
oldest data is dropped to make room. When that happens, `truncated` in the `.run.json` file is `true`, and
`spikes_dropped` and `samples_dropped` say how much was lost, so the exported files start later than time 0.

For complete data from long runs, export the batch-run file and run it with bionet-cli: the command line keeps
every spike.

## Run settings (the Setup tab)

The **Setup** tab of the side panel (Analyze workspace; also File > Document properties and Simulation >
Seed and time step) holds everything that decides what a run produces. All of it is saved in the network file.

| Field | What it means |
|---|---|
| Title, Description | Name and notes of the experiment. The title becomes the file name when you save. |
| Random seed | The start number of the random-number generator (random inputs, random connections). The same seed and the same network give exactly the same spikes every time. **New seed** picks another one. |
| Time step | How far the simulation moves per step, in ms. Smaller is more accurate and slower. Click the box and type a value; dragging does not change it. |
| Duration | How long **Run protocol** runs, in simulated ms. The tab shows how many steps that is (`duration / time step`, rounded). |

Changing the seed or the time step changes the network itself, so the next run rebuilds it (the tab says so).
Both changes can be undone with `Ctrl+Z`.

### Run protocol

**Run protocol** (button on Analyze's Home ribbon or Setup tab, Simulation > Run protocol, or `Ctrl+F5`)
rebuilds the network and runs exactly the duration, as fast as the engine can, then stops. It starts from a fresh
build every time, so it gives the same result as `bionet-cli run` on the exported batch-run file with `--steps` set
to the number of steps shown in the tab. Press **Stop**, Space or Pause to stop early. When the button is grey,
hover over it to see why (the engine is still starting, a lesson is open, or the network has no group).

The duration and timed changes apply to **Run protocol**. **Run continuously** runs at the selected speed without applying the protocol. Both actions explain when they will replace a recording, and offer to preserve unexported results before restarting.

**File > Save experiment / results...** preserves the recorded network, original seed and engine identity, spikes and retained traces. If you changed the network after recording, the file also keeps that edited draft. Reopen the experiment to review the recorded network, then choose **File > Restore saved draft** to recover later edits. Review recordings is nondestructive; explicit rewind requires matching live engine state and confirmation.

## Timed changes (protocol)

The table under **Timed changes** in the Setup tab changes a parameter at a given time during **Run protocol**. Example: switch an input current on at 100 ms and off at 600 ms.

- **+ Add change** adds a row. Pick the group, the parameter and the new value, and type the time in ms.
- Rows are kept sorted by time. The × button removes a row.
- A change at time `t` takes effect from step `round(t / time step)` on: that step still uses the old value, the
  next one is the first computed with the new value. This is the same rule `bionet-cli run` uses for the
  `protocol` list of a batch-run file, so both give the same spikes.
- Parameters marked **(rebuild)** belong to the network's structure and cannot change during a run; the engine
  refuses them. Change those in Properties and run again instead.
- The changes only apply to **Run protocol**. **Run continuously** keeps every value as it is.

The table is the `protocol` section of the saved file, so a protocol written by hand or by another tool plays
back the same way.

## Parameter sweep (the Sweep tab)

The **Sweep** tab (Tools > Parameter sweep) runs the network once per value of one parameter and plots what you
measure: for example the firing rate of a group against its input current (an f-I curve).

1. **Group to change** and **Parameter**: what to vary (for example group `E`, parameter `i_e`, the input current).
2. **From**, **To**, **Points**: the values, evenly spaced (5 points from 0 to 100 pA are 0, 25, 50, 75, 100 pA).
   The boxes show the parameter's unit.
3. **Group to measure** and **Measure**: what to read from each run.
   - *firing rate (Hz)*: spikes per neuron per second.
   - *1 / mean gap between spikes (Hz)*: one over the mean time between two spikes of a neuron, the textbook f-I
     definition.
   - *spike count*: all spikes of the group.
4. **Run length** and **Measure from**: each run lasts the run length; the measure ignores everything before
   **Measure from**, while the network settles.
5. **Parallel runs**: how many runs go at the same time on the full engine. It is greyed out when the built-in
   engine runs the sweep, because the built-in engine runs one point at a time.

Press **Run sweep**. Each point starts from a fresh build with the same seed, so a point only differs from the
others in the swept value. The sweep runs in the background; you can keep working. When it finishes, the tab shows
the curve (drawn like the f-I curve instrument, with units on both axes) and a table with one row per value.

- The **Note** column says why a row is empty or zero: "failed: …" with the reason when a run could not start,
  "no spikes in the measuring window", or "no gaps to measure: fewer than 2 spikes per neuron". Above the curve,
  "8 of 11 points worked" tells you when some runs failed.
- **Export CSV** opens the export window for `<name>.sweep.csv`: one row per point, columns
  `<group>.<parameter>,<measure>,error` (for example `E.i_e,rate_hz,error`). Failed points have an empty measure
  and the reason in `error`.
- **Open as instrument** shows the result as an f-I curve tab in the bottom panel.
- **Export for the command-line tool** opens the export window for `<name>.sweep.json` in the `bionet-sweep/1`
  format; after saving it shows the command (see "Running the network from the command line"). Use this for large
  sweeps or for running on another computer. The file holds the network, the components it uses, the values and the
  measuring window. Timed changes are not part of a sweep.

The built-in engine is used when it can run every component of the network; otherwise the sweep needs the full
engine. When neither can run it, the tab names the groups that need the full engine.

## Experiment log (the Log tab)

The **Log** tab (Tools > Experiment log) keeps a diary of your runs. BioNet adds one entry each time a run stops
(Pause, or the end of Run the whole experiment). Single steps are not logged. An entry has:

- the date and time (UTC) and how long ago that was, and whether it was a normal run or a whole experiment,
- the simulated time span, the seed, the time step and the engine,
- what you changed since the previous run (the same names as in Edit > Undo, for example "Change seed"),
- the mean firing rate of every group over the run.

Type in the note box and press **Add note** to add your own remarks between runs.

The log is kept in a file next to the network: `my_net.bionet.json` gets `my_net.bionet-log.jsonl`, one JSON
object per line, so it is easy to read with a script (`pandas.read_json("my_net.bionet-log.jsonl", lines=True)`).
The tab shows the file's full path and an **Open folder** button. Entries made before the network was first saved
are written when you save it. Opening a network shows its log.

## Status bar

The bar at the bottom of the window (on in the Analyze workspace; View > Panels > Status bar elsewhere) shows,
from left to right:

- the engine and its version (*Built-in engine* is the small simulator used when the full engine is missing;
  *Full engine* is BioNet's complete simulator, which runs on Julia),
- the compute device: *CPU (built-in engine)* for the built-in engine; for the full engine *Compute device: auto,
  CPU or GPU (graphics card)*, as chosen in Settings > Advanced, which applies the next time BioNet starts,
- the size of the built network: neurons, synapses and the memory the engine uses for it (*network not built yet*
  before the first build),
- the seed and the time step,
- while running, how fast the simulation goes compared with real time (*0.25× real time* means one simulated
  second takes four seconds),
- a warning when the recorded history is full. The app keeps the newest 2,000,000 spikes and 200,000 samples per
  trace; older data is dropped (see "When the history is full" above).

## Instruments for projects

**Tools > Add instrument** opens the same instruments as the **Add instrument** menu of the bottom panel. The new
instrument opens as a tab in the bottom panel and uses the selected group, or the first group that fits. An
instrument that no group fits is greyed out and says what it needs. Every instrument has a **?** button at the right
of its toolbar that says what it shows and what to try. Times are in ms, voltages in mV, currents in pA, rates in Hz
(spikes per second).

| Instrument | Axes | Controls | Readouts | Getting the data out |
|---|---|---|---|---|
| f-I curve (firing rate vs input) | across: the swept parameter with its unit (for example `cell.i_e (pA)`); up: the chosen measure (Hz, or spike count) | Group, Vary (parameter), from, to, points, Measure, Run sweep | "first firing at … (the rheobase)", "highest rate … Hz"; failed values listed under the readout as "value …: reason" | Run the same sweep in the Sweep tab and press Export CSV |
| ISI histogram (time between spikes) | across: time between spikes (ms); up: count | Group, Bins | number of intervals and their mean (ms); CV (0 = clock-like, 1 = random); firing rate (Hz per neuron) | Spikes as CSV; compute the gaps in your script |
| Group firing rate (PSTH) | across: t (ms); up: firing rate (Hz) | Group, Bin (1, 5, 10 or 50 ms) | mean rate per neuron (Hz), group size, bin width | Spikes as CSV |
| Traces (values over time) | across: t (ms); up: the recorded value with its unit (for example `v (mV)`) | Group | - | Traces as CSV |
| Difference of two traces | across: t (ms); up: `A - B` with its unit | Group, A #, B # (neurons, counting from 0), \|A - B\| | "largest gap … at t = … ms"; which neurons A and B are | Traces as CSV |
| Phase plane | across and up: the two chosen values with their units | Group, across, up, Nullclines, Arrows, Fixed points, Clear paths; click to start a path | for each fixed point: where it is, what paths near it do, its kind (for example "unstable spiral"), and a "math" line (trace, determinant and eigenvalues of the Jacobian); a key for the marker shapes | - |
| Bifurcation scan (rest or rhythm) | across: the scanned parameter with its unit; up: the first value with its unit | Group, Scan (parameter), Set range, from, to | "Hopf point (where rest and rhythm switch) at … ≈ …" | - |
| Space-time (cable) | across: t (ms); up: neuron (compartment); colour: voltage (mV) | Group | number of compartments and samples, voltage range | Traces as CSV (every compartment is recorded while the tab is open) |
| Voltage along the cable V(x) | across: neuron (compartment); up: voltage (mV) | Group | - | Traces as CSV |
| Gating curves (channel gates) | across: voltage (mV); up: fraction open (0 to 1), or time constant (ms) | Group, Time constants | how far each gate is open at the starting voltage, or how fast it settles | - |

Weights of learning synapses are recorded only during the learning lessons; those lessons open the weight plot
themselves.
