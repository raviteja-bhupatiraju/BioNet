# Welcome: how this course works

## What this course is {#welcome}

This course follows the textbook *Brain Simulation* by Anthony Maida. You do not need the book.
It keeps the textbook's order, one unit per part.
Unit 0 is this welcome. Units 1 to 7 each cover one big topic, from single neurons to dynamics.

Every lesson has two halves.
The Reference tab, which you are reading now, explains the ideas in plain words.
The Lesson tab runs an experiment on the canvas.

## How each lesson works {#book-use}

The course teaches by building models and showing their results.
It gives short programs and pseudocode as reference versions.
You can check your own understanding against them.

You learn by doing.
So every lesson has its own experiments.
Each key result becomes three moves: you predict, you run, and you check.
A prediction is just your best guess, made before you look.
Wrong guesses are fine; they show you what to watch for.
When a published figure shows a curve, the course re-creates it live.
Then it draws the published curve under yours.

:::note
Sometimes the printed textbook has a slip, such as a wrong number in a caption.
The course points it out in a box for readers of the textbook and gives the right value.
:::

## How much maths you need {#maths}

You need no biology and only school algebra to start.
The course brings in each new tool when it is first used.
Unit 2 starts from Ohm's law and builds up step by step.
Where a lesson leans on an idea such as a rate of change, it gives a short "Math refresher" first.
If you can code, you already know the core trick.
A simulation is a loop that updates every cell's numbers by one small time step, again and again.

## Where to look {#panels}

The course map on the left lists the units and lessons.
The Reference tab on the right is this text.
The canvas in the middle is your lab bench.
The Lesson tab next to it tells you what to do next.

{{try panels}}

## Your first run {#first-run}

A [[neuron]] is a brain cell that sends electrical signals.
Its signal is a [[spike]]: a brief pulse of voltage, about 1 ms long.

The canvas shows two groups of model neurons.
The orange group fires at random. It is the input.
The blue group gets a steady push of 300 pA as well.
A pA, or picoampere, is a tiny unit of electric current.
Voltage is measured in millivolts (mV), thousandths of a volt.

A steady push makes a cell fire like a clock.
Its voltage climbs to a [[threshold]], the cell fires, and the voltage resets.
The threshold is the voltage at which a spike is triggered.
The firing rate is counted in spikes per second, or hertz (Hz).
Move the current below to see how the rate follows.

{{widget w_rate_clock}}

Press Run. The raster plot has one row per neuron and time along the bottom.
Each dot in the raster is one spike of one neuron.
Then click one blue cell to see its voltage line.

{{try first_run}}

## How this course relates to other books {#other-books}

This course sits between two kinds of books.
Some teach artificial neural networks with simple units.
Others teach computational neuroscience with detailed cells.
The textbook and this course walk the path from one to the other.

:::book pages=7-8
:::
