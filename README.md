# BioNet

**Build a brain circuit, press Run, and watch it think.**

BioNet is a free desktop app for learning how neurons work. You drag nerve cells onto a canvas, wire them together, and see them fire in real time. No coding and no textbook needed.

![A BioNet network of three inputs, three competing choice cells and a shared group of inhibitory cells, running live](docs/img/readme-network.png)

*The "Winner takes all" example. Three inputs compete, and the strongest one wins while the others are silenced. The dots along the bottom are the cells firing.*

## What you can do

- **Learn by playing.** A guided path of short lessons and mini-games takes you from "what is a neuron?" to building your own circuits.
- **Build freely.** Pick parts from the shelf, connect them, and change any setting while the network runs.
- **See what is happening.** Live plots show when each cell fires and how its voltage rises and falls.
- **Start from examples.** About 90 ready-made networks, from a single cell to chains, competitions and balanced excitation and inhibition.
- **For classrooms too.** There are guides for students, teachers and researchers in [`docs/guide`](docs/guide/README.md).

## Get it (Windows)

1. Open the [latest release](https://github.com/raviteja-bhupatiraju/BioNet/releases/latest).
2. Download `BioNet-Setup-0.1.0-slim.exe` and run it.

The installer can set up Julia for you, which gives the most detailed simulations. If you skip that, BioNet still works with its built-in engine.

## Your first five minutes

1. Open BioNet and choose **Browse examples**.
2. Pick **Winner takes all** and press **Run**.
3. Click the input cells and change their rates. Watch the winner change.

## License

Free to use under the MIT or Apache-2.0 license, at your choice.
