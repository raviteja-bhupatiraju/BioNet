# BioNet user guide

![BioNet starting up: the splash screen with a spiking voltage trace](img/splash.png)

BioNet is a hands-on simulator for learning computational neuroscience. You build small networks of model neurons, press **Run**, and watch them spike. A full course and a game sit on top of the simulator, and together they cover the book *Brain Simulation* by Anthony S. Maida, chapter by chapter.

The book is the **reference**. BioNet is where you learn by doing. Each section of the book becomes a lesson, a lab, a mini-game or a boss level. You predict what a model will do, run it, and check what happened.

## Who it is for

- **Students (about 12 to 18 and up)** who like games and simulations more than long reading. Start with the [Student guide](student-guide.md).
- **Teachers** running BioNet in a classroom or computer lab. See the [Teacher guide](teacher-guide.md).
- **Anyone installing or fixing BioNet.** See [Install and troubleshooting](install-and-troubleshooting.md).
- **Developers** who want to change or extend BioNet. See the [Architecture overview](architecture.md).

## What is inside

| Part | What you do there |
|---|---|
| **The lab** (the main window) | Select a type in Toolbox, click Add to canvas, connect groups, edit Properties, and press Run to see spikes and voltages. |
| **The course** (`Course` button) | 78 lessons in 8 units, Unit 0 (Preface) to Unit 7 (Chapter 7). Each lesson pairs a short reading page with an experiment card. |
| **The game** (`Play` button) | A world map with one world per chapter: levels, stars, XP, ranks, badges, bosses, mini-games, daily practice and streaks. |
| **The Reference** | The book companion: plain-language pages with equations you can explore, figures you can reproduce, and a glossary. |
| **Instruments** (`Add instrument`) | f-I curves, ISI histograms, PSTH, phase planes, bifurcation scans, space-time plots, weights and gating curves. |
| **Examples** | 85 ready-made networks to open and change. |

## Quick start (Windows)

**Option 1: the installer (recommended).**

1. Run `BioNet-Setup-<version>.exe`. This standard installer includes its own copy of Julia, so every lesson works without anything else.
2. Start **BioNet** from the Start menu.
3. The first start can take up to a minute while Julia gets ready. You can press **Continue without waiting** and start reading meanwhile.
4. Choose **Start learning**, or **Continue without a name** to skip personalization. Both open the learning map.

**Option 2: from source.** If you have a built `bionet-app.exe` (see [architecture.md](architecture.md#building-and-testing)), run in PowerShell from the repository folder:

```powershell
scripts\run.ps1            # uses target-win\...\bionet-app.exe or dist\dn1\windows-release\bionet-app.exe
scripts\run.ps1 -Build     # builds first with the local MSVC toolchain
scripts\run.ps1 -Julia C:\path\to\julia.exe
```

`run.ps1` looks for Julia in this order: `-Julia`, `BIONET_JULIA`, a bundled `julia\bin\julia.exe` next to the app, then `julia` on `PATH`. It stops with an error if it finds none. To run without Julia, start `bionet-app.exe` directly; it then uses the built-in engine (below).

## System requirements

| | Needed | Notes |
|---|---|---|
| Operating system | Windows 10 or 11, 64-bit (x64) | The installer is x64 only. Linux builds exist for development. |
| Screen | 900 × 600 window or larger | 1280 × 800 or more is comfortable. |
| Graphics | A GPU that the `wgpu` renderer supports (DirectX 12 or Vulkan) | Any ordinary integrated graphics is enough for drawing. |
| Julia 1.13 | **Optional** | Included in the standard installer. Without Julia, BioNet runs its **built-in engine**: simple neuron models work, lessons that need the full engine open in **Reading mode** (you can read, explore equations and widgets, but not run their experiments). |
| NVIDIA GPU with CUDA | **Optional** | Only speeds up very large networks (above about 180 000 neurons by default). Controlled with `BIONET_BACKEND=cpu|gpu|auto`. See [GPU notes](install-and-troubleshooting.md#gpu-notes). |
| Network | Not needed | BioNet works fully offline. It never sends data anywhere. |

## Where things are saved

- Settings, profiles and progress: `%APPDATA%\BioNet` (override with `BIONET_HOME`).
- Your networks and exports: `Documents\BioNet` (override with `BIONET_DOCS_DIR`).

Details are in [Install and troubleshooting](install-and-troubleshooting.md#where-your-data-lives).

## The guides

- [Student guide](student-guide.md): the game, the course, the lab, and every panel, with pictures.
- [Teacher guide](teacher-guide.md): classroom setup, the teacher view, exports, and how the course maps to the book.
- [Install and troubleshooting](install-and-troubleshooting.md): installers, Julia, the built-in engine, GPU, common problems.
- [Architecture overview](architecture.md): crates, engines, data trees, checkers, building and testing.

All screenshots in these guides were made by BioNet's own headless screenshot harness, so they show the current interface. Most use the dark theme; a few show the light theme (in [`img/light/`](img/light/)).

For the editor workflow, see [Toolbox](student-guide.md#toolbox), [Build a network](student-guide.md#build-a-network), and [Properties](student-guide.md#properties). **F1** opens the same workflow summary inside the app.
