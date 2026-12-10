# Install and troubleshooting

This page explains how to install BioNet, what Julia does, how BioNet behaves without it, optional GPU acceleration, and how to fix common problems.

**Contents**

1. [Installers: bundled and slim](#1-installers-bundled-and-slim)
2. [The first start](#2-the-first-start)
3. [Engines: the full engine and the built-in engine](#3-engines-the-full-engine-and-the-built-in-engine)
4. [Reading mode and practice versions](#4-reading-mode-and-practice-versions)
5. [GPU notes](#gpu-notes)
6. [Common problems and fixes](#common-problems-and-fixes)
7. [Where your data lives](#where-your-data-lives)
8. [Environment variables and command-line options](#8-environment-variables-and-command-line-options)

---

## 1. Installers: bundled and slim

There are two Windows installers. Both are 64-bit only and need no administrator rights: they install for you only, into `%LOCALAPPDATA%\Programs\BioNet`, with a Start menu entry. (Started as an administrator, the setup also offers to install for all users, into `C:\Program Files\BioNet`.)

| Installer | Size | Julia | Use it when |
|---|---|---|---|
| `BioNet-Setup-<version>.exe` (standard, "bundled") | large | A Julia 1.13 runtime is included in `{app}\julia` | Almost always. Every lesson works offline out of the box. |
| `BioNet-Setup-<version>-slim.exe` | small | Uses Julia 1.13 already on the computer (`julia` on `PATH`, or `BIONET_JULIA`) | Julia is already installed, or disk space is tight. |

The slim installer has a checkbox, ticked by default: **Install or update Julia with winget**. It runs `winget` as you (no administrator rights needed) and installs the current Julia 1.13 release, or updates an older one installed the same way. It needs internet. BioNet finds that Julia even before you sign out and in again. If Julia is missing and `winget` is not available either, the installer warns: "Without Julia, BioNet runs on its built-in engine: the simple neurons work, many course experiments are read-only." You can install anyway and add Julia later.

Both installers contain the app (`bionet-app.exe`), the command-line runner (`bionet-cli.exe`), the code generator (`bionet-codegen-julia.exe`), the Julia engine sources (`engine-julia\`), the component library, lessons and examples, and these guides as web pages (`docs\html\`, opened in your browser from **Help → Student guide / Teacher guide**, or from the Start menu entry **BioNet guide**; each page works offline and can be sent on its own). The course, the game data, lessons and examples are also built into `bionet-app.exe` itself. The book PDF is **not** included.

Upgrades install over the previous version in place; profiles and progress are kept (they live in `%APPDATA%\BioNet`, not in the program folder).

Building the installers yourself is described in [architecture.md](architecture.md#building-and-testing).

### macOS: build it yourself

There is no ready-made Mac download yet; build one on a Mac (macOS 11 or newer, Apple Silicon or Intel):

1. Install the Xcode Command Line Tools: `xcode-select --install`.
2. Install Rust from <https://rustup.rs> and open a new Terminal.
3. Copy the BioNet source folder to the Mac (the `target*` and `dist` folders are not needed), then in Terminal:

```
cd path/to/BioNet
bash scripts/build-macos.sh --download-julia 1.13.3
```

The script builds the programs, downloads the official Julia 1.13.3 for that Mac (checking its published checksum), and makes `dist/macos/BioNet.app` and `dist/macos/BioNet-<version>-<arch>.dmg`. The first build takes 10–30 minutes. Open the disk image and drag BioNet to Applications. `bash scripts/build-macos.sh --help` lists the options: `--julia DIR` uses a Julia already installed, `--arch x86_64` builds for Intel Macs from an Apple Silicon Mac, `--no-julia` leaves Julia out.

The app is signed only for the Mac that built it. To run it on another Mac, copy it to Applications there and run once `xattr -dr com.apple.quarantine /Applications/BioNet.app`. To give it to other people without that step you need an Apple Developer account: `--sign "Developer ID Application: NAME (TEAMID)" --notarize PROFILE` signs it and has Apple notarize it (`PROFILE` is a name saved with `xcrun notarytool store-credentials`).

## 2. The first start

![The splash screen: "Starting the simulation engine… The first start can take up to a minute while the full engine loads", with Continue without waiting](img/splash.png)

On start, BioNet launches its full engine (Julia) in the background. The first start on a machine takes longer (up to about a minute) because Julia compiles the engine code. Later starts reuse that work and are much faster.

- You can press **Continue without waiting** and use the app while the engine starts. The engine pill in the top-right corner shows **Starting engine…**.
- If the engine has not answered after about 8 seconds, the splash screen and the top bar offer **Use the built-in engine now** (also in **Simulation → Engine**). Press it if you do not want to wait (for example, to read and do simple lessons).
- If the engine does not answer within a minute, BioNet switches to the built-in engine by itself and tells you so.

![The top bar while the engine starts: "Starting engine…" and "Use the built-in engine now"](img/engine-hung.png)

## 3. Engines: the full engine and the built-in engine

BioNet has two simulation engines:

| | Full engine (Julia) | Built-in engine |
|---|---|---|
| Needs | Julia 1.13 (bundled or installed) | nothing |
| Models | every component: Hodgkin-Huxley, cables, compartments, plasticity rules, dynamical systems, your own `.bn` components | the core models: leaky integrate-and-fire, Poisson input, exponential conductance synapse and its STDP version |
| Speed | multi-threaded; optional GPU | single-threaded, fine for small networks |
| Engine pill (top right) | **Full engine** (green) | **Built-in engine** (blue) |

The built-in engine follows the same step rules as the full engine for the shared models, so results for those models agree exactly.

**When BioNet falls back to the built-in engine**, it shows a note that stays until you close it: "The full engine (Julia) is not running, so BioNet is using its built-in engine. Simple neurons work; some components are greyed out until the full engine runs." Click the blue **Built-in engine** pill (or **Simulation → Engine → About the engines…**) to open the Engine window. Its **Details** give the reason:

- "The full engine's files (the engine-julia folder) were not found next to BioNet, so BioNet is using its built-in engine. Reinstall BioNet with the standard installer to get the full engine." (the installation has no `engine-julia` folder and `BIONET_ROOT` does not point to one)
- "Julia was not found on this computer (…), so BioNet is using its built-in engine. Install BioNet with the standard installer, which includes Julia, or see Help > Student guide." (the engine folder is there, but Julia could not be started; the brackets name the program BioNet tried)
- "The Julia engine stopped (…), so BioNet is using its built-in engine. Restart BioNet to try the full engine again." (the reason from Julia is shown in the brackets)
- "The full engine did not start within a minute, so BioNet is using its built-in engine. Restart BioNet to try the full engine again."
- "BioNet is using its built-in engine, as you asked. Restart BioNet to use the full engine again." (after **Use the built-in engine now**)

![Toast messages, including the blue built-in engine message](img/toasts.png)

To force an engine for testing, start BioNet with `--engine julia` (default; falls back when Julia is missing), `--engine ref` (built-in engine only) or `--engine mock` (a test engine with made-up neurons; lessons do not run on it).

## 4. Reading mode and practice versions

Many course lessons, and every lesson from Unit 4 on, need the full engine. Without it:

- The lesson opens in **Reading mode**: "Reading mode. This lesson's experiments need BioNet's full engine, and it is not running on this computer. You can still read every page, look at the figures and move the widget sliders." Equation explorers and widgets still work, because they run inside the app.
- Lessons with a **Practice version** run a simpler model neuron on the built-in engine instead ("The idea is the same").
- On the world map, such levels show **Needs the full engine**. Their card offers **Open Reference**.

![Reading mode on a Reference page](img/reading-mode.png)

![A lesson's practice version note](img/practice-version.png)

Lessons that are not in this version yet say so at the top of their Reference page ("This lesson arrives in a later update. You can read about it now.").

![A Reference page for a lesson that arrives in a later update](img/reference-coming-soon.png)

To get the full engine, install the standard (bundled) installer, or install Julia 1.13 (`winget install --id Julialang.Julia`) and make sure `julia` is on `PATH` or `BIONET_JULIA` points to `julia.exe`. Then restart BioNet.

## GPU notes

GPU acceleration is optional and only helps very large networks. The CPU engine is used for everything else.

- **Requirements:** an NVIDIA GPU with a current driver (CUDA), the full Julia engine, and the GPU package environment `engine-julia\gpu` (CUDA.jl). The engine only loads GPU support when that folder contains both `Project.toml` and `Manifest.toml`; otherwise it runs on the CPU (with `BIONET_BACKEND=gpu` it logs "gpu: no instantiated environment at …").
- **GPU-ready installer:** an installer built with `scripts\make-installer.ps1 -WithGpu` (bundled flavour only) already contains the instantiated GPU environment: its `Manifest.toml` in `engine-julia\gpu` and the CUDA.jl packages in `{app}\julia\local\share\julia`, which the bundled Julia searches by default. Nothing to download, no administrator rights needed. Such an installer is 1-3 GB larger. If the build machine had no NVIDIA GPU, CUDA.jl may still download its CUDA runtime on the first GPU run (into `%USERPROFILE%\.julia`, no admin rights).
- **Standard installers** do not include it. Set it up once per user, online, without administrator rights, in a folder you own, and point the engine at it with `BIONET_GPU_ENV`:

  ```powershell
  $gpu = "$env:LOCALAPPDATA\BioNet\gpu"
  New-Item -ItemType Directory -Force $gpu | Out-Null
  Copy-Item "$env:LOCALAPPDATA\Programs\BioNet\engine-julia\gpu\Project.toml" $gpu
  & "$env:LOCALAPPDATA\Programs\BioNet\julia\bin\julia.exe" --project=$gpu -e "using Pkg; Pkg.instantiate(); Pkg.precompile()"
  [Environment]::SetEnvironmentVariable('BIONET_GPU_ENV', $gpu, 'User')
  ```

  (With the slim installer use your own `julia` instead of the bundled `julia.exe`.) The packages go into your Julia depot (`%USERPROFILE%\.julia`). Restart BioNet afterwards. Instantiating directly in the installed `engine-julia\gpu` folder also works with the per-user install; an all-users install under `C:\Program Files` would need an administrator terminal because it writes `Manifest.toml` into the program folder.

- **`BIONET_BACKEND`** chooses the backend:
  - `auto` (default, or unset): use the GPU only for networks of at least `BIONET_GPU_MIN_NEURONS` neurons (default 180 000; measured crossover of an RTX 4090 against 8 CPU threads) whose components the GPU backend supports.
  - `gpu`: use the GPU whenever it can, regardless of size.
  - `cpu`: never load CUDA.
- When GPU support is loaded, the engine version string (in the engine log and in `bionet-cli` output) ends in `+gpu-<device>`, for example `+gpu-RTX4090`.
- The engine falls back to the CPU and logs the reason when CUDA is not functional or a network uses something the GPU backend does not support.
- `JULIA_NUM_THREADS` sets the number of CPU threads of the engine (`scripts\run.ps1` sets it to at most 8).

## Editing components and Julia code in VS Code

Components (the neuron, synapse and input models) are written in BioNet's small model language (`.bn` files). The full engine turns each one into Julia code. You can read and change both in [VS Code](https://code.visualstudio.com/).

| Menu item (**Tools**) | What it does |
|---|---|
| **Edit component source in VS Code** | Opens the `.bn` file of the selected group's component (or the selected link's synapse). For a group, expand **Appearance and source** in **Properties** to find **Edit source**. Components that cannot be copied offer **View source**. An editable built-in is first copied to your own folder (`%APPDATA%\BioNet\components\lif.bn`, id `user.lif`, shown as **My lif**), so the original stays as it is. Find the copy in **Toolbox**, select it, then use **Add to canvas**. |
| **Show generated Julia code** | Writes the Julia code the engine would run for that component to `%APPDATA%\BioNet\generated\<id>.jl` and opens it. This file is only for reading: BioNet rewrites it when the component changes, and edits there are ignored. Change the `.bn` file instead. |
| **Open engine folder in VS Code** | Opens the `engine-julia` folder (the engine itself) in a new VS Code window. Changes there apply only after you restart BioNet. |
| **Reload user components** (`Ctrl+R`) | Reads all your component files again, for example after you add one by hand. |

**How changes are picked up.** BioNet checks your component files about once a second. When you save, it reads the file again. If it works, the new version replaces the old one and the next **Build** sends it to the engine. If the file has a mistake, BioNet keeps the last working version and shows the mistake in **Problems** with the file name and the line, for example `12:20: error[...]: ...`. **Edit source** then opens the file at that line.

**Which program opens.** BioNet looks for VS Code in this order: the editor set in Settings (`editor_command` in `settings.json`, such as a full path to `code` or `codium`); `code` on `PATH` (`code.cmd` on Windows); `%LOCALAPPDATA%\Programs\Microsoft VS Code\bin\code.cmd`; on macOS, the app in `/Applications`. If none is found, the file opens with your system's default program.

**Notes**
- A few built-in components (`bionet.lif`, `bionet.poisson`, `bionet.exp_cond`, `bionet.exp_cond_stdp` and the cable models) run with the engine's own fast code. For those, the `.bn` file only gives parameters and ports. Your copy (`user.lif`) runs from its own equations, through the generated Julia code. `bionet.exp_cond`, `bionet.exp_cond_stdp` and the cable models cannot be copied (their copies would not run): **Edit component source** opens their source read-only instead (in `%APPDATA%\BioNet\generated\source\`).
- The built-in engine cannot run your own components. Use the full engine (Julia).
- In a source checkout (the folder with `Cargo.toml` and `components/`), **Edit component source** opens the repository file directly, and saved changes replace the built-in while BioNet runs. The next app build includes them.

## Common problems and fixes

| Problem | What to do |
|---|---|
| **The engine pill says "Built-in engine"** and lessons are in Reading mode | Read the message BioNet showed when it switched: it names the reason. Most often Julia is not installed (slim installer) or not on `PATH`. Install the standard installer, or set `BIONET_JULIA` to the full path of `julia.exe`, then restart. |
| **The first start takes very long** | Normal the first time on a machine (Julia compiles the engine). Press **Continue without waiting**, or **Use the built-in engine now** for simple lessons. Start BioNet once on each lab PC before class. |
| **"The full engine did not start within a minute"** | Antivirus software scanning Julia on first run is a common cause. Try again; if it repeats, check that `julia.exe --version` works in a terminal. |
| **"The Julia engine stopped (…)"** | The text in brackets is the engine's own error. Restart BioNet. If it repeats, look at the crash log (**Help → Show the crash log**) and report the message. |
| **A level says "Needs the full engine"** | The built-in engine is running. Use **Open Reference** to read, or get the full engine (above). |
| **A level says "Coming soon"** | The level is not in this version yet. Nothing to fix. |
| **"This profile was saved by a newer BioNet. Progress will not be saved."** | The profile was opened by a newer version on another machine. Update BioNet on this machine. |
| **The window is small and things are cut off** | BioNet needs at least 900 × 600. Maximise the window or lower **Text size** in Settings. |
| **Text is too small or too big** | Settings → **Text size**. |
| **Spikes lighting up or confetti are distracting** | Settings → **Reduce motion**. |
| **I lost my network** | BioNet autosaves every 10 seconds. On the next start it asks **Pick up where you left off?** → **Restore it**. Saved networks are in `Documents\BioNet`. |
| **"Could not save: there is no folder for your networks"** | BioNet could not find your Documents folder. Set `BIONET_DOCS_DIR` to a writable folder. |
| **The world map / stars are gone** | Game features are off. Turn them on in Settings (**Game features**), or ask your teacher (the class setting may decide). |
| **`scripts\run.ps1` says "note: Julia not found"** | Julia is optional: the script still starts BioNet, on the built-in engine. For the full engine pass `-Julia C:\path\to\julia.exe` or set `BIONET_JULIA`. The script sets `BIONET_ROOT` to the folder that contains `engine-julia\`. |
| **"No bionet-app.exe found"** (run.ps1) | Build it with `scripts\build-release.ps1`, or fetch a dn1 build with `scripts/fetch-windows-dev.sh` in WSL. |
| **The app crashed** | **Help → Show the crash log** shows the last crash (`crash.log` in `%APPDATA%\BioNet`). |

## Where your data lives

| What | Where (Windows) | Override |
|---|---|---|
| Settings | `%APPDATA%\BioNet\settings.json` | `BIONET_HOME` moves the whole folder |
| Profile list and teacher settings (PIN hash, class settings) | `%APPDATA%\BioNet\profiles.json` | |
| One folder per profile: game progress and lesson progress and notes | `%APPDATA%\BioNet\profiles\<id>\game.json`, `progress.json` | |
| Imported student files (teacher) | `%APPDATA%\BioNet\imports\` | |
| Autosave, recent files, crash log | `%APPDATA%\BioNet\autosave.bionet.json`, `recent.json`, `crash.log` | |
| Your own components (`*.bn`) and generated Julia code for viewing | `%APPDATA%\BioNet\components\`, `%APPDATA%\BioNet\generated\` | `BIONET_HOME` |
| Your networks (`*.bionet.json`), student and class exports, exported notes | `%USERPROFILE%\Documents\BioNet` | `BIONET_DOCS_DIR` |

On Linux and macOS the config folder is `$XDG_CONFIG_HOME/bionet` (or `~/.config/bionet`) and the documents folder is `~/BioNet`.

Nothing is stored anywhere else, and nothing is sent over the network. Deleting `%APPDATA%\BioNet` resets BioNet completely (all profiles and progress).

## 8. Environment variables and command-line options

**Command line** (`bionet-app.exe --help`):

| Option | Meaning |
|---|---|
| `--engine julia\|ref\|mock` | Choose the engine (default `julia`, falling back to the built-in engine). |
| `--profile ID` | Start with this game profile (classroom shortcuts). |
| `--headless …` | Scripted runs and screenshots without a window (developers; see [architecture.md](architecture.md#screenshots-and-the-headless-harness)). |

**Environment variables:**

| Variable | Meaning |
|---|---|
| `BIONET_JULIA` | Full path of `julia.exe` to use. Default: the bundled runtime, else `julia` on `PATH`. |
| `BIONET_ROOT` | Folder that contains `engine-julia\` (default: found next to the app or its parent folders). |
| `BIONET_HOME` | Settings, profiles and progress folder. |
| `BIONET_DOCS_DIR` | Networks and exports folder. |
| `BIONET_BACKEND` | `auto`, `cpu` or `gpu` (Julia engine backend). When it is not set, BioNet passes the backend chosen in Settings to the engine when the engine starts. |
| `BIONET_GPU_ENV` | Folder of an instantiated GPU environment (default `engine-julia\gpu`); see [GPU notes](#gpu-notes). |
| `BIONET_GPU_MIN_NEURONS` | Neuron count from which `auto` uses the GPU (default 180000). |
| `JULIA_NUM_THREADS` | CPU threads of the Julia engine. |
| `BIONET_COMPONENTS_DIR`, `BIONET_LESSONS_DIR`, `BIONET_TUTORIAL_DIR`, `BIONET_GAME_DIR` | Authors only: load components, lessons, the course or the game data from a folder instead of the built-in copy. |
