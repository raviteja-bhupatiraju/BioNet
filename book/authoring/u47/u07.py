"""Unit 7 — Dynamical System Models of Neural Spiking (book ch. 7, pp. 253-280)."""
import sys, os
sys.path.insert(0, os.path.dirname(__file__))
from common import *
from pins import P

U = "u07_dynamical_systems"
DT = 0.01
LO, DS, VDP, FHN = "book.linear_osc", "book.damped_spring", "book.vanderpol", "book.fhn"
LV, LZ, IZ = "book.lotka_volterra", "book.lorenz", "book.izhikevich2007"
WUI = "L-tutorial-ui"
PH = "instrument:phase"
REF_STRO = "Strogatz SH (1994) Nonlinear Dynamics and Chaos. Addison-Wesley."
REF_BD = "Boyce WE, DiPrima RC (1997) Elementary Differential Equations and Boundary Value Problems, 6th ed. Wiley."
REF_FH = "FitzHugh R (1961) Impulses and physiological states in theoretical models of nerve membrane. Biophys J 1:445-466."
REF_IZ = "Izhikevich EM (2007) Dynamical Systems in Neuroscience. MIT Press."
REF_WIL = "Wilson HR (1999) Spikes, Decisions, and Actions. Oxford University Press."
TIME = "Time is in the book's time units; BioNet shows one unit as 1 ms."


def ch7(pages):
    return MAIDA + f" Chapter 7, pp. {pages}."


def tr(pop, st):
    return {"pop": pop, "state": st, "neuron": 0}


def phase(pop, title=None, nullclines=False, vf=False, fp=False, overlays=None, x="x1", y="x2"):
    d = {"kind": "phase", "x": tr(pop, x), "y": tr(pop, y)}
    if title:
        d["title"] = title
    if nullclines:
        d["nullclines"] = True
    if vf:
        d["vector_field"] = True
    if fp:
        d["fixed_points"] = True
    if overlays:
        d["overlays"] = overlays
    return d


def ov(csv, x, y, label, fig):
    d = {"csv": "book/reference/out/" + csv, "x_col": x, "y_col": y, "label": label}
    if fig:
        d["figure"] = fig
    return d


def probes2(pops, states=("x1", "x2")):
    return [probe(p, s) for p in pops for s in states]


# ---------------------------------------------------------------- t07_01
def t07_01():
    slug = "t07_01_state_space"
    net = {"dt_ms": DT, "seed": 1, "pops": [pop("osc", LO, [("m11", 0), ("m12", 1), ("m21", -2), ("m22", 0), ("b1", 0), ("b2", 0), ("x1_0", 1), ("x2_0", 0)])], "projs": []}
    rec = {"duration_ms": 10.0, "probes": probes2(["osc"])}
    PHI = [phase("osc", "Phase plane", vf=True)]
    steps = [
        narrative("state", "The state of a system",
                  "The state is the list of numbers that tells you everything about a system right now. For a swinging spring: its position and its speed.\n\n"
                  "For a neuron reduced to two variables: the voltage and a slow recovery variable. Two numbers, so the state is a point in a plane."),
        narrative("field", "Arrows everywhere",
                  "At every point of the plane, the equations say where the state moves next. Draw a small arrow there and you get a direction field.\n\n"
                  "A trajectory simply follows the arrows. Here the rules are dx1/dt = x2 and dx2/dt = -2 x1."),
        prediction("predict_path", "Follow the arrows",
                   "The state starts at (1, 0). Which way does it move first?",
                   choice(["Up (x2 grows)", "Down (x2 becomes negative)", "Right (x1 grows)"], 1),
                   "At (1, 0), dx1/dt = 0 and dx2/dt = -2 × 1 = -2. So the state moves straight down at first, then curves round: clockwise.",
                   extra_observe=[xq("trace_at", "osc", state="x2", t_ms=0.1)], instruments=PHI),
        checkpoint("trajectory", "Run it",
                   [c(q("v_max", "osc", 0, 10, state="x1"), approx(1.0, 1e-4))],
                   "The oscillator should start at (1, 0) with m12 = 1 and m21 = -2. Reload the lesson to restore it.",
                   "The state goes down, round and back. After 4.443 time units it is back at (1, 0) within a thousandth. The orbit closes. " + TIME,
                   extra_conditions=[xm(xq("trace_at", "osc", state="x2", t_ms=0.1), lt(0)),
                                     xm(xq("trace_at", "osc", state="x1", t_ms=4.443), approx(1.0, 1e-3)),
                                     xm(xq("trace_at", "osc", state="x2", t_ms=4.443), approx(0.0, 1e-3))],
                   instruments=PHI),
        narrative("no_crossing", "No crossings",
                  "The rules do not mention time, so the system is called autonomous. Each point of the plane has exactly one arrow.\n\n"
                  "If two trajectories crossed, the crossing point would need two directions. That is impossible, so trajectories never cross."),
        reflection("why_2d", "Why reduce to two?",
                   "The Hodgkin-Huxley model has four variables. Why do modellers like to reduce it to two?",
                   "A two-variable system can be drawn and understood completely in a plane. The essential spike mechanism, a fast voltage and a slow recovery, survives the reduction."),
    ]
    L = lesson(slug, "State, phase space and trajectories",
               "See a system as a moving point. Two state variables make a phase plane; the equations draw an arrow at every point, and a trajectory follows the arrows without ever crossing another one.",
               misc("A trajectory in the phase plane can cross itself, like a path drawn over time.",
                    "On paper, paths often cross, and we draw trajectories as curves that look like routes on a map.",
                    "In an autonomous system each point has one direction, so trajectories never cross (book p. 257). Honest caveat: in a system driven by a time-varying input, or in a projection of a higher-dimensional system onto a plane, the drawn curves can cross.",
                    "predict_path asks for the direction at one point; no_crossing turns the uniqueness of that direction into the no-crossing rule."),
               ["Describe a 2-D system as two coupled rate rules.",
                "Read a direction field and follow it.",
                "Explain why trajectories of an autonomous system never cross."],
               [LO], [ch7("253-257"), REF_STRO], net, rec, steps,
               ["The state variables tell everything about the system now.",
                "dx/dt = f(x) draws a direction at every point of the phase plane.",
                "Trajectories follow the arrows and never cross in an autonomous system."],
               [quiz("An nth-order system has ... state variables.", ["1", "n", "2n"], 1,
                     "The order is the number of state variables."),
                quiz("Autonomous means the rules...", ["Do not depend explicitly on time", "Have no input"], 0,
                     "Time does not appear on the right-hand side, so each point has one fixed direction.")],
               {"items": ["7.1"], "pages": [253, 254, 255]})
    E = extras(slug, "needs", ["t04_05_gating_curves", "t02_10_izhikevich_model"], ["7.1"], [253, 255], equations=["7.1-7.2"],
               steps={"state": {"reader_anchor": "state"},
                      "field": {"reader_anchor": "field", "widget": "w_field", "requires": [WUI]},
                      "predict_path": {"reader_anchor": "field", "requires": [PH]},
                      "trajectory": {"reader_anchor": "trajectory", "requires": [PH], "note": "the graded run needs nothing new; only the phase-plane view waits for L-instruments"},
                      "no_crossing": {"reader_anchor": "no-crossing"}, "why_2d": {"reader_anchor": "why-2d"}},
               note="T-D5: steps marked instrument:phase are shown once L-instruments provides the phase view; their graded runs already pass on the Julia engine.")
    WG = {"w_field": {"kind": "field2d", "title": "Direction field of the spring",
                      "caption": "Click a start point. The trajectory follows the arrows and closes on itself.",
                      "plane": "state", "x": {"name": "x1", "label": "x1 (position)", "min": -2, "max": 2}, "y": {"name": "x2", "label": "x2 (speed)", "min": -2, "max": 2},
                      "dx": "x2", "dy": "-2*x1", "vector_field": True, "fixed_points": True,
                      "starts": [{"x": 1, "y": 0}, {"x": 1, "y": 1}], "draggable_starts": True, "integrate": {"dt": 0.01, "t_max": 10}}}
    R = f"""
# State, phase space and trajectories

## The state of a system {{#state}}
Chapters 4 to 6 modelled neurons by their currents. Chapter 7 changes the point of view. It treats a neuron as a **dynamical system**: a few numbers, the **state variables**, that together say everything about the system at one moment, plus rules for how they change.

The number of state variables is the system's **order** or dimension. The Hodgkin-Huxley patch has four: V, m, h and n. The book notes that it can be reduced to two, a fast voltage and a slow recovery variable, without losing the essence of the spike.

## Arrows everywhere {{#field}}
A two-dimensional system has two rules:

$$ \\dot x_1 = f(x_1, x_2), \\qquad \\dot x_2 = g(x_1, x_2) $$ {{eq=7.1}}

Each rule may depend on both variables, so the system is **coupled**. Plot x₁ across and x₂ up: every point of this **phase plane** is a possible state. At each point the pair (f, g) is an arrow showing where the state goes next. Draw many arrows and you have a **vector field**; draw them all the same length and it is a **direction field**.

{{{{widget w_field}}}}

## Run it {{#trajectory}}
A **trajectory** is the path a state traces as time runs. Start the spring system ẋ₁ = x₂, ẋ₂ = −2x₁ at (1, 0). The arrow there points straight down. The state curves round clockwise and comes back to (1, 0) after about 4.44 time units.

## No crossings {{#no-crossing}}
Time does not appear on the right-hand side of the rules. Such a system is **autonomous**: the same point always has the same arrow. So two trajectories can never cross: at the crossing the state would need two different directions.

:::quote page=257 words=24
In an autonomous system, a trajectory cannot cross itself for then there would be two different derivative vectors at that point
:::

## Why reduce to two? {{#why-2d}}
Planes can be drawn, and two-dimensional systems can be understood completely: every trajectory either settles to a point, circles a loop, or runs away. That is why Unit 7 works in two dimensions.

:::book pages=253-255
Read along: Maida, *Brain Simulation*, §7.1, pp. 253–255. The no-crossing rule is stated at the end of §7.2.1, p. 257.
:::
"""
    write_lesson(U, slug, L, E, R, WG)


# ---------------------------------------------------------------- t07_02
def t07_02():
    slug = "t07_02_linear_oscillator"
    spring = [("m11", 0), ("m12", 1), ("m21", -2), ("m22", 0), ("b1", 0), ("b2", 0)]
    net = {"dt_ms": DT, "seed": 1, "pops": [
        pop("osc_a", LO, spring + [("x1_0", 1), ("x2_0", 0)]), pop("osc_b", LO, spring + [("x1_0", 1), ("x2_0", 1)]),
        pop("spring", DS, [("m", 1), ("k", 0), ("a", 2), ("x1_0", 1), ("x2_0", 0)])], "projs": []}
    rec = {"duration_ms": 20.0, "probes": probes2(["osc_a", "osc_b", "spring"])}
    F71 = [phase("osc_a", "Fig 7.1a re-created", vf=True, overlays=[ov("fig7_1.csv", "x1_ic0", "x2_ic0", "book, inner ellipse", "7.1"), ov("fig7_1.csv", "x1_ic1", "x2_ic1", "book, outer ellipse", "7.1")]),
           phase("osc_b", "Outer ellipse"),
           {"kind": "trace", "title": "Fig 7.1b re-created", "traces": [{"pop": "osc_a", "state": "x1"}, {"pop": "osc_a", "state": "x2"}],
            "overlays": [ov("fig7_1.csv", "t", "x1_ic0", "book, x1", "7.1")]}]
    steps = [
        narrative("two_first_order", "One second-order equation, two first-order ones",
                  "Newton's law for a spring involves acceleration, a second derivative. Give the speed its own name, x2, and the position x1.\n\n"
                  "Now there are two first-order rules: the position changes by the speed, and the speed changes by the force. With stiffness 2, mass 1 and no friction, dx1/dt = x2 and dx2/dt = -2 x1."),
        prediction("predict_period", "The period",
                   "The solution from (1, 0) is x1 = cos(√2 t). After what time does it repeat? (2π/√2.)",
                   numeric(4.44, 0.05, "time units"),
                   "2π/√2 ≈ 4.443 time units. " + TIME,
                   extra_observe=[xq("crossing_period", "osc_a", (0, 20), state="x1", level=0)]),
        checkpoint("fig71", "Two ellipses",
                   [c(q("v_max", "osc_b", 0, 20, state="x1"), approx(P["t07_02.osc_b_amp"], 0.001))],
                   "The two oscillators should start at (1, 0) and (1, 1). Reload the lesson to restore them.",
                   "The period is 4.443 and x1 follows cos(√2 t) to six decimals. The outer ellipse reaches x1 = 1.225 = √(1 + 1/2): the quantity x1² + x2²/2 never changes.",
                   extra_conditions=[xm(xq("crossing_period", "osc_a", (0, 20), state="x1", level=0), approx(P["t07_02.period"], 0.01)),
                                     xm(xq("trace_at", "osc_a", state="x1", t_ms=2.5), approx(-0.923403, 1e-4)),
                                     xm(xq("trace_at", "osc_a", state="x1", t_ms=10.0), approx(-0.0049687, 1e-4))],
                   instruments=F71),
        narrative("centre", "A centre",
                  "Every start point gives its own closed ellipse. The ellipses nest inside each other.\n\n"
                  "The origin, where both rates are zero, is a fixed point. This pattern of nested orbits around a fixed point is called a centre."),
        prediction("predict_push", "A small push",
                   "We nudge the spring from (1, 0) to (1.1, 0). Does it return to the old ellipse?",
                   choice(["Yes, it returns", "No, it stays on a new, slightly bigger ellipse"], 1),
                   "Nothing pulls it back. Each start point keeps its own ellipse forever: a centre is only neutrally stable."),
        manipulation("damping", "Add friction",
                     "Give the spring some friction: set spring.k to 0.3 and run. What happens to the ellipse?",
                     [pe("spring", "k", 0.3, 0.01)],
                     "With friction the ellipse becomes an inward spiral. After 15 time units the swing is below a tenth of its start. Friction removes energy at every turn.",
                     conditions=[c(q("v_max", "spring", 15, 20, state="x1"), lt(P["t07_02.damped_max_lt"]))],
                     controls=ctl([("spring", "k")], [("spring", "k", 0, 2, 0.1)]),
                     extra_conditions=[xm(xq("trace_min", "spring", (15, 20), state="x1"), gt(-P["t07_02.damped_max_lt"]))],
                     instruments=[phase("spring", "Damped spring", vf=True)]),
        reflection("neuron_link", "Back to neurons",
                   "Why is a linear oscillator a poor model of a spiking neuron?",
                   "Its amplitude depends on where it starts, and any push changes it for good. Real spikes have a fixed shape that restores itself after a disturbance."),
    ]
    L = lesson(slug, "A spring: the linear oscillator",
               "Turn Newton's law for a spring into two first-order equations and run them. Each start point traces its own ellipse with period 4.44: a centre. Friction turns the ellipses into an inward spiral.",
               misc("All oscillations settle into one preferred size.",
                    "Many everyday oscillators, like a clock pendulum with its escapement, do keep one size.",
                    "A linear undamped oscillator keeps whatever amplitude it started with; only nonlinear systems have a preferred size, a limit cycle (book p. 259). Honest caveat: real springs have friction, so they slowly stop instead.",
                    "fig71 runs two start points that keep two different ellipses; predict_push makes the consequence explicit."),
               ["Convert a second-order equation into two first-order ones.",
                "Reproduce Fig 7.1 and measure the period 2π/√2.",
                "Recognise a centre: nested closed orbits, neutrally stable.",
                "See friction turn a centre into an inward spiral."],
               [LO, DS], [ch7("255-258"), REF_BD], net, rec, steps,
               ["A second-order equation becomes two first-order ones.",
                "x1 = cos(√2 t): period 2π/√2 ≈ 4.44.",
                "A centre: nested ellipses, each start point keeps its own.",
                "Friction turns the centre into an inward spiral."],
               [quiz("The undamped spring's fixed point is a...", ["Stable spiral", "Centre"], 1,
                     "Orbits close on themselves around it, neither spiralling in nor out."),
                quiz("Perturbing a centre...", ["Returns it to the old orbit", "Moves it to a new orbit"], 1,
                     "Nothing restores the old amplitude; the new start point has its own ellipse.")],
               {"items": ["7.2", "7.3"], "figures": ["7.1"], "pages": [255, 256, 257, 258]})
    ref_step = checkpoint("fig71_overlay", "Against the book's curve",
                          [c(q("v_max", "osc_a", 0, 20, state="x1"), approx(1.0, 1e-4))],
                          "The oscillator should start at (1, 0). Reload the lesson to restore it.",
                          "The simulated x1 lies on the reference curve of Fig 7.1 to within a millionth.",
                          extra_conditions=[{"kind": "reference", "trace": tr("osc_a", "x1"), "csv": "book/reference/out/fig7_1.csv",
                                             "t_col": "t", "y_col": "x1_ic0", "window": W(0, 20), "stat": "max_abs", "test": le(1e-5)}])
    E = extras(slug, "needs", ["t07_01_state_space"], ["7.2", "7.2.1"], [255, 258], figures=["7.1"], equations=["7.3-7.7"],
               steps={"two_first_order": {"reader_anchor": "first-order"}, "predict_period": {"reader_anchor": "period"},
                      "fig71": {"reader_anchor": "period", "requires": [PH, "instrument:overlay"]},
                      "centre": {"reader_anchor": "centre"}, "predict_push": {"reader_anchor": "centre"},
                      "damping": {"reader_anchor": "friction", "requires": [PH]}, "neuron_link": {"reader_anchor": "neurons"}},
               deferred=[{"after": "fig71", "requires": ["runner:reference"], "step": ref_step,
                          "why": "reference conditions need CheckContext; bionet-book-check grades lessons with check() (NEEDS U47-1)."}],
               note="book.linear_osc is the generic linear 2-D system the plan requested as book.linear2 (params m11..m22, b1, b2, x1_0, x2_0).")
    R = """
# A spring: the linear oscillator

## Two first-order equations {#first-order}
A mass on a spring obeys

$$ m\\ddot x + k\\dot x + ax = 0 $$ {eq=7.3}

three forces adding to zero: inertia, friction (k) and the spring's pull (a). A second derivative is awkward to simulate, so we give the speed a name. With x₁ = x (position) and x₂ = ẋ (speed):

$$ \\dot x_1 = x_2, \\qquad \\dot x_2 = -\\frac{1}{m}(a x_1 + k x_2) $$ {eq=7.5}

Take a = 2, m = 1 and no friction (k = 0):

$$ \\dot x_1 = x_2, \\qquad \\dot x_2 = -2x_1 $$ {eq=7.6}

## The period {#period}
From (1, 0) the solution is x₁ = cos(√2 t) and x₂ = −√2 sin(√2 t) (eq 7.7). Both repeat after 2π/√2 ≈ 4.44 time units. Position and speed are a quarter cycle apart.

{{figure 7.1}}

Start a second spring at (1, 1). It traces a bigger ellipse. Along each orbit x₁² + x₂²/2 stays constant (it is the spring's energy), so the outer one reaches x₁ = √1.5 ≈ 1.225.

## A centre {#centre}
Every start point has its own closed orbit, nested inside the others. At the origin both rates are zero: a **fixed point**. Nested closed orbits around a fixed point make a **centre**. Push the spring onto a neighbouring orbit and it stays there: a centre is neutrally stable.

## Friction {#friction}
Put friction back (k > 0). Each turn loses a little energy, and the ellipse becomes an inward spiral toward the fixed point. Section 7.3 will classify this as a stable spiral.

## Back to neurons {#neurons}
A neuron's spike has a fixed size that comes back after a disturbance. A linear oscillator cannot do that: its size is set by where it starts. For that we need nonlinear systems, next lesson.

:::quote page=257 words=14
They form a set of nested, closed elliptic orbits. This configuration of global trajectories is called a center.
:::

:::book pages=255-258
Read along: Maida, *Brain Simulation*, §7.2 and §7.2.1, pp. 255–258, Figure 7.1.
:::
"""
    write_lesson(U, slug, L, E, R)


# ---------------------------------------------------------------- t07_03
def t07_03():
    slug = "t07_03_van_der_pol"
    net = {"dt_ms": DT, "seed": 1, "pops": [
        pop("vdp_in", VDP, [("c", 3), ("x1_0", 1), ("x2_0", 0)]), pop("vdp_out", VDP, [("c", 3), ("x1_0", -1), ("x2_0", 0)]),
        pop("vdp_far", VDP, [("c", 3), ("x1_0", 0.5), ("x2_0", 0)])], "projs": []}
    rec = {"duration_ms": 40.0, "probes": probes2(["vdp_in", "vdp_out", "vdp_far"])}
    F72 = [phase("vdp_in", "Fig 7.2a re-created", vf=True, overlays=[ov("fig7_2.csv", "x1_ic0", "x2_ic0", "book, from (1, 0)", "7.2"), ov("fig7_2.csv", "x1_ic1", "x2_ic1", "book, from (-1, 0)", "7.2")]),
           phase("vdp_out", "From (-1, 0)"),
           {"kind": "trace", "title": "Fig 7.2b re-created", "traces": [{"pop": "vdp_in", "state": "x1"}, {"pop": "vdp_in", "state": "x2"}],
            "overlays": [ov("fig7_2.csv", "t", "x1_ic0", "book, x1", "7.2")]}]
    per = lambda p: xm(xq("crossing_period", p, (15, 40), state="x1", level=0), approx(P["t07_03.period"], 0.05))
    amp = lambda p, tol=0.01: xm(xq("trace_max", p, (15, 40), state="x1"), approx(P["t07_03.amp"], tol))
    steps = [
        narrative("negative_damping", "Damping that changes sign",
                  "Van der Pol replaced the spring's friction by c(x² - 1). For small swings, with |x| below 1, the friction is negative and the swing grows.\n\n"
                  "For big swings the friction is positive and the swing shrinks. Growth and shrinking meet at one size.",
                  equations=[{"component": VDP, "ode": 0, "caption": "eq 7.10a"}, {"component": VDP, "ode": 1, "caption": "eq 7.10b"}]),
        prediction("predict_converge", "Inside and outside",
                   "One trajectory starts at (1, 0), another at (-1, 0). Where do they end up?",
                   choice(["On two different loops", "On the same loop", "At the origin"], 1),
                   "Both join one loop, with the same period and the same size.",
                   extra_observe=[xq("trace_max", "vdp_in", (15, 40), state="x1"), xq("trace_max", "vdp_out", (15, 40), state="x1")], instruments=F72),
        checkpoint("limit_cycle", "One cycle",
                   [c(q("v_max", "vdp_in", 15, 40, state="x1"), approx(P["t07_03.amp"], 0.01))],
                   "Both oscillators need c = 3, starting at (1, 0) and (-1, 0). Reload the lesson to restore them.",
                   "Both settle on the same loop: period 8.86 and peak x1 = 2.02. The time course is not a sine. It drifts slowly, then jumps fast.",
                   extra_conditions=[per("vdp_in"), per("vdp_out"), amp("vdp_out"),
                                     xdiff(xq("trace_max", "vdp_in", (15, 40), state="x1"), xq("trace_max", "vdp_out", (15, 40), state="x1"), between(-0.01, 0.01))],
                   instruments=F72),
        narrative("attractor", "A stable attractor",
                  "This loop is a limit cycle. Nearby trajectories are pulled onto it, from inside and from outside, so it is a stable attractor.\n\n"
                  "Limit cycles exist only in nonlinear systems. The linear spring could never do this."),
        manipulation("kick", "Kick it",
                     "Move the third oscillator's start far outside the loop: set x1_0 = 3 and x2_0 = 1, then run.",
                     [pe("vdp_far", "x1_0", 3, 0.01), pe("vdp_far", "x2_0", 1, 0.01)],
                     "From far outside it falls onto the same loop within two cycles: the same period, the same peak. A limit cycle forgets where you started.",
                     conditions=[c(q("v_max", "vdp_far", 20, 40, state="x1"), approx(P["t07_03.amp"], 0.02))],
                     controls=ctl([("vdp_far", "x1_0"), ("vdp_far", "x2_0")], [("vdp_far", "x1_0", -3, 3, 0.5), ("vdp_far", "x2_0", -2, 2, 0.5)]),
                     extra_conditions=[xm(xq("crossing_period", "vdp_far", (15, 40), state="x1", level=0), approx(P["t07_03.period"], 0.05))],
                     instruments=[phase("vdp_far", "From far outside", vf=True)]),
        reflection("heart", "Hearts and circuits",
                   "Van der Pol's equation has modelled heartbeats and electronic circuits. What property makes it suitable?",
                   "It keeps a self-sustained rhythm with a fixed size, and it returns to that rhythm after a disturbance."),
    ]
    L = lesson(slug, "Van der Pol: an oscillator that keeps its size",
               "Replace the spring's friction with friction that changes sign. Trajectories from inside and outside join one loop of fixed size and period: a stable limit cycle, the first nonlinear oscillator of the unit.",
               misc("Oscillations need an outside push to keep going.",
                    "Swings, pendulums and springs all stop unless someone keeps pushing them.",
                    "The van der Pol system oscillates by itself (an intrinsic oscillator) and returns to the same cycle after any disturbance (book p. 259). Honest caveat: a real circuit needs a power supply; the model hides it in the negative friction.",
                    "predict_converge and limit_cycle run the oscillator without any input; kick starts it far away and it comes back to the same cycle."),
               ["See a limit cycle attract trajectories from inside and outside.",
                "Contrast a limit cycle with the linear centre.",
                "Describe the relaxation shape: slow drifts and fast jumps."],
               [VDP], [ch7("258-260"), REF_FH, REF_STRO], net, rec, steps,
               ["Negative friction for small swings, positive for large ones.",
                "One stable limit cycle: period 8.86 for c = 3, peak x1 about 2.",
                "The time course is a relaxation oscillation, not a sine."],
               [quiz("A limit cycle is...", ["A family of nested loops", "An isolated loop that attracts nearby trajectories"], 1,
                     "Nested loops are a centre; a limit cycle is alone and attracting."),
                quiz("For |x| < 1 the van der Pol friction is...", ["Positive", "Negative"], 1,
                     "c(x² - 1) is negative there, so small swings grow.")],
               {"items": ["7.4"], "figures": ["7.2"], "pages": [258, 259, 260]})
    E = extras(slug, "needs", ["t07_02_linear_oscillator"], ["7.2.2"], [258, 260], figures=["7.2"], equations=["7.8-7.11"],
               steps={"negative_damping": {"reader_anchor": "negative-damping"}, "predict_converge": {"reader_anchor": "one-cycle", "requires": [PH]},
                      "limit_cycle": {"reader_anchor": "one-cycle", "requires": [PH, "instrument:overlay"]},
                      "attractor": {"reader_anchor": "attractor"}, "kick": {"reader_anchor": "attractor", "requires": [PH]},
                      "heart": {"reader_anchor": "heart"}})
    R = """
# Van der Pol: an oscillator that keeps its size

## Damping that changes sign {#negative-damping}
Balthasar van der Pol changed one term of the spring equation. He replaced the constant friction k by c(x² − 1):

$$ \\ddot x + c(x^2 - 1)\\dot x + x = 0 $$ {eq=7.8}

When |x| > 1 the friction is positive and big swings shrink. When |x| < 1 it is **negative** and small swings grow. In between there is one size where the two balance.

To simulate it, the book uses Liénard's change of variables, x₁ = x and x₂ = ẋ/c + x³/3 − x (eq 7.9), which gives

$$ \\dot x_1 = c\\left(x_1 - \\frac{x_1^3}{3} + x_2\\right), \\qquad \\dot x_2 = -\\frac{x_1}{c} $$ {eq=7.10}

with c = 3 in the book (eq 7.11). The cubic term makes the system nonlinear.

## One cycle {#one-cycle}
Start at (1, 0) and at (−1, 0). Both trajectories end on the same loop: period 8.86 time units, x₁ swinging between about −2.02 and +2.02. The time course is not a sine wave. x₁ drifts slowly, then jumps quickly to the other side. This shape is called a **relaxation oscillation**.

{{figure 7.2}}

## A stable attractor {#attractor}
:::quote page=259 words=13
Deviations from the trajectory return to the limit cycle and this is what is meant by the term stable attractor.
:::
The loop is a **limit cycle**: an isolated closed orbit. Start inside, outside or far away; you end up on it. Compare the linear spring, where every start point keeps its own orbit. Limit cycles exist only in nonlinear systems. Because the system needs no input to keep going, the book calls it an **intrinsic oscillator**.

## Hearts and circuits {#heart}
The van der Pol equation was first used for electronic valve circuits and has been used to model the heartbeat: rhythms with a fixed size that recover after a disturbance. Next lesson, FitzHugh adds an input to it and gets a model neuron.

:::book pages=258-260
Read along: Maida, *Brain Simulation*, §7.2.2 (first part), pp. 258–260, Figure 7.2.
:::
"""
    write_lesson(U, slug, L, E, R)


# ---------------------------------------------------------------- t07_04
def t07_04():
    slug = "t07_04_fhn_excitability"
    base = [("a", 0.7), ("b", 0.8), ("c", 3), ("ramp_rate", 0), ("t_ramp", 0)]
    net = {"dt_ms": DT, "seed": 1, "pops": [
        pop("fhn_rest", FHN, base + [("I", 0), ("x1_0", 1), ("x2_0", 0)]),
        pop("fhn_fire", FHN, base + [("I", -0.4), ("x1_0", 1), ("x2_0", 0)]),
        pop("fhn_b", FHN, base + [("I", -0.4), ("x1_0", 0), ("x2_0", 1)]),
        pop("fhn_edge", FHN, base + [("I", 0), ("x1_0", 1), ("x2_0", 0)])], "projs": []}
    rec = {"duration_ms": 200.0, "probes": probes2(["fhn_rest", "fhn_fire", "fhn_b", "fhn_edge"])}
    F73 = [phase("fhn_fire", "Fig 7.3a re-created (I = -0.4)", vf=True, overlays=[ov("fig7_3.csv", "x1_ic0", "x2_ic0", "book, from (1, 0)", "7.3"), ov("fig7_3.csv", "x1_ic1", "x2_ic1", "book, from (0, 1)", "7.3")]),
           phase("fhn_b", "From (0, 1)")]
    F74 = [phase("fhn_rest", "Fig 7.4a re-created (I = 0)", vf=True, overlays=[ov("fig7_4.csv", "x1_ic0", "x2_ic0", "book, from (1, 0)", "7.4")]),
           {"kind": "trace", "title": "Fig 7.4b re-created", "traces": [{"pop": "fhn_rest", "state": "x1"}, {"pop": "fhn_rest", "state": "x2"}],
            "overlays": [ov("fig7_4.csv", "t", "x1_ic0", "book, x1", "7.4")]}]
    steps = [
        narrative("excitable", "Excitable",
                  "A neuron rests until input pushes it into firing. FitzHugh made van der Pol's oscillator behave like that.\n\n"
                  "He added an input I and a slow recovery variable with its own parameters a and b. x1 plays the role of the voltage.",
                  equations=[{"component": FHN, "ode": 0, "caption": "eq 7.13a (with ramp and port terms set to zero)"}, {"component": FHN, "ode": 1, "caption": "eq 7.13b"}]),
        prediction("predict_two_i", "Two inputs",
                   "One model neuron gets I = 0, another I = -0.4. In this model a negative I is the depolarising input. Which one oscillates?",
                   choice(["I = 0", "I = -0.4", "Both"], 1),
                   "I = -0.4 oscillates. I = 0 settles to rest.",
                   run_ms=60.0, observe=[q("spike_count", "fhn_rest", 2, 60), q("spike_count", "fhn_fire", 2, 60)]),
        checkpoint("rest", "Rest at I = 0",
                   [c(q("spike_count", "fhn_rest", 2, 60), approx(0, 0))],
                   "fhn_rest needs I = 0 and start (1, 0). Reload the lesson to restore it.",
                   "From (1, 0) the state settles at (1.199, -0.624), the book's '(1.2, -0.62)'. Both rates are zero there: a stable equilibrium.",
                   run_ms=60.0,
                   extra_conditions=[xm(xq("trace_at", "fhn_rest", state="x1", t_ms=60), approx(P["t07_04.eq_x1"], 0.005)),
                                     xm(xq("trace_at", "fhn_rest", state="x2", t_ms=60), approx(P["t07_04.eq_x2"], 0.005))],
                   instruments=F74),
        checkpoint("fire", "Fire at I = -0.4",
                   [c(q("spike_count", "fhn_fire", 0, 60), approx(P["t07_04.fire_count60"], 0))],
                   "fhn_fire and fhn_b need I = -0.4, starting at (1, 0) and (0, 1). Reload the lesson to restore them.",
                   "Both starts join the same limit cycle with period 11.23. The model neuron fires regularly as long as the input stays on.",
                   run_ms=60.0,
                   extra_conditions=[xm(xq("crossing_period", "fhn_fire", (15, 60), state="x1", level=0), approx(P["t07_04.period"], 0.05)),
                                     xm(xq("crossing_period", "fhn_b", (15, 60), state="x1", level=0), approx(P["t07_04.period"], 0.05)),
                                     xdiff(xq("trace_max", "fhn_fire", (15, 60), state="x1"), xq("trace_max", "fhn_b", (15, 60), state="x1"), between(-0.01, 0.01))],
                   instruments=F73),
        narrative("bifurcation", "A bifurcation",
                  "Somewhere between I = 0 and I = -0.4, the resting point loses its stability and the cycle appears.\n\n"
                  "A small change of a parameter that causes a qualitative change of behaviour is called a bifurcation. I is the bifurcation parameter."),
        challenge("find_edge", "Find the edge",
                  "Find the input closest to zero that still makes fhn_edge fire regularly. I can go down to -0.36; try steps of 0.01.",
                  [c(q("spike_count", "fhn_edge", 100, 200), ge(5))],
                  "Regular firing starts between I = -0.33 and I = -0.34. Linear analysis puts the loss of stability at I ≈ -0.3465 (t07_08); the cycle already exists a little before that.",
                  hints=["Start at I = -0.36 and move toward zero in steps of 0.01.", "Look for spikes after t = 100, when the start-up has died away."],
                  controls=ctl([("fhn_edge", "I")], [("fhn_edge", "I", -0.36, 0.2, 0.01)]),
                  solution=[ps("fhn_edge", "I", -0.34)], run_ms=200.0,
                  instruments=[phase("fhn_edge", "Near the edge", vf=True)]),
        reflection("rest_is_equilibrium", "What rest means",
                   "In this picture, what is a 'resting neuron'?",
                   "A stable equilibrium of the dynamical system: small disturbances die away and the state returns to it."),
    ]
    L = lesson(slug, "FitzHugh-Nagumo: rest or fire",
               "FitzHugh's model neuron is van der Pol's oscillator with an input. With I = 0 it rests at a stable equilibrium; with I = -0.4 it fires on a limit cycle. Find the edge between the two.",
               misc("A neuron's resting state and its firing are separate mechanisms.",
                    "Rest looks like 'nothing happening' and firing looks like a separate machine switching on.",
                    "It is one system with two regimes: changing I changes the stability of the equilibrium, and a limit cycle takes over (book p. 261). Honest caveat: real neurons also have slow currents that can switch regimes.",
                    "rest and fire run the same equations with two values of I; find_edge has the learner move between the two regimes with one parameter."),
               ["Switch a model neuron between rest and repetitive firing with one parameter.",
                "Locate the resting equilibrium.",
                "Define a bifurcation."],
               [FHN], [ch7("260-262"), REF_FH, REF_IZ], net, rec, steps,
               ["FitzHugh-Nagumo is an excitable van der Pol oscillator with input I.",
                "I = 0: stable equilibrium at (1.199, -0.624).",
                "I = -0.4: limit cycle with period 11.23.",
                "A bifurcation is a qualitative change as a parameter varies."],
               [quiz("At I = 0, the FitzHugh-Nagumo model...", ["Oscillates", "Rests"], 1,
                     "It settles at a stable equilibrium near (1.2, -0.62)."),
                quiz("A bifurcation is...", ["A fixed point", "A qualitative change as a parameter varies"], 1,
                     "Here the equilibrium loses stability and a cycle appears.")],
               {"items": ["7.5"], "figures": ["7.3", "7.4"], "pages": [260, 261, 262]})
    E = extras(slug, "needs", ["t07_03_van_der_pol"], ["7.2.2"], [260, 262], figures=["7.3", "7.4"], equations=["7.12-7.13"],
               steps={"excitable": {"reader_anchor": "excitable"}, "predict_two_i": {"reader_anchor": "two-inputs"},
                      "rest": {"reader_anchor": "two-inputs", "requires": [PH, "instrument:overlay"]},
                      "fire": {"reader_anchor": "two-inputs", "requires": [PH, "instrument:overlay"]},
                      "bifurcation": {"reader_anchor": "bifurcation"}, "find_edge": {"reader_anchor": "edge", "requires": [PH]},
                      "rest_is_equilibrium": {"reader_anchor": "bifurcation"}})
    R = """
# FitzHugh-Nagumo: rest or fire

## Excitable {#excitable}
A van der Pol oscillator never stops. A neuron does: it rests until input arrives. Richard FitzHugh (1961) changed van der Pol's equations so that one parameter decides between rest and rhythm. The result, also called the Bonhoeffer-van der Pol model, was the first reduced model of the Hodgkin-Huxley neuron.

$$ \\dot x_1 = c\\left(x_1 - \\frac{x_1^3}{3} + x_2 + I\\right), \\qquad \\dot x_2 = -\\frac{1}{c}(x_1 + b x_2 - a) $$ {eq=7.12}

The book uses a = 0.7, b = 0.8 and c = 3 (eq 7.13). x₁ plays the voltage, x₂ a slow recovery variable, and I the input.

:::erratum page=261
The book calls I an inward current, but with these signs it is a **negative** I that drives the model to fire (I = −0.4 oscillates, I = 0 rests). Read I as the input with its sign flipped, or as −(inward current).
:::

## Two inputs {#two-inputs}
With I = 0, trajectories from (1, 0) and (0, 1) both stop at a single point near (1.2, −0.62): a **stable equilibrium**, where both rates are zero. That is a resting neuron.

{{figure 7.4}}

With I = −0.4 the same starts join a **limit cycle** with period 11.23: a neuron firing regularly.

{{figure 7.3}}

## A bifurcation {#bifurcation}
:::quote page=261 words=21
This represents a qualitative change in the stability of the equilibrium cause by a quantitative change in I.
:::
Between I = 0 and I = −0.4 the equilibrium becomes unstable and a cycle takes over. A qualitative change caused by a small change in a parameter is a **bifurcation**, and I is the **bifurcation parameter**. FitzHugh used exactly this to model how a neuron becomes excitable.

## Find the edge {#edge}
Lower I from 0 in small steps. From (1, 0), regular firing first appears at I = −0.34; at I = −0.33 the model fires once and settles. Lesson t07_08 computes the edge from the Jacobian: the equilibrium loses stability at I ≈ −0.3465.

:::book pages=260-262
Read along: Maida, *Brain Simulation*, §7.2.2 "Neuronal excitability and bifurcations", pp. 260–262, Figures 7.3 and 7.4.
:::
"""
    write_lesson(U, slug, L, E, R)


# ---------------------------------------------------------------- t07_05
def t07_05():
    slug = "t07_05_other_systems"
    net = {"dt_ms": DT, "seed": 1, "pops": [
        pop("lv", LV, [("a", 1), ("alpha", 0.5), ("c", 1), ("gamma", 0.5), ("x1_0", 2), ("x2_0", 1)]),
        pop("lz1", LZ, [("sigma", 10), ("r", 28), ("b", 8 / 3), ("x1_0", 1), ("x2_0", 1), ("x3_0", 1)]),
        pop("lz2", LZ, [("sigma", 10), ("r", 28), ("b", 8 / 3), ("x1_0", 1 + 1e-8), ("x2_0", 1), ("x3_0", 1)])], "projs": []}
    rec = {"duration_ms": 40.0, "probes": [probe("lv", "x1"), probe("lv", "x2"), probe("lv", "inv"), probe("lz1", "x1"), probe("lz1", "x3"), probe("lz2", "x1")]}
    steps = [
        narrative("rabbits_foxes", "Rabbits and foxes",
                  "Many rabbits feed many foxes. More foxes eat more rabbits. Fewer rabbits starve the foxes. Then the rabbits recover.\n\n"
                  "Both populations cycle, with the foxes lagging behind. Lotka and Volterra wrote this as two equations."),
        prediction("predict_lag", "Who comes first?",
                   "We start with 2 rabbits and 1 fox. Which population reaches 3 first?",
                   choice(["The rabbits", "The foxes", "Both at the same time"], 0),
                   "The rabbits grow first, because there are few foxes. The foxes follow more than a time unit later.",
                   extra_observe=[xq("crossing_time", "lv", (0, 10), state="x1", level=3), xq("crossing_time", "lv", (0, 10), state="x2", level=3)]),
        checkpoint("lv_cycle", "The cycle",
                   [c(q("v_max", "lv", 0, 40, state="x1"), approx(P["t07_05.lv_max"], 0.01))],
                   "The predator-prey system should start with 2 rabbits and 1 fox (a = c = 1, alpha = gamma = 0.5). Reload the lesson to restore it.",
                   "The rabbits peak first; the foxes cross the same level more than a time unit later. A quantity built from both populations stays constant to better than 1e-4, so every orbit is closed.",
                   extra_conditions=[xdiff(xq("trace_max", "lv", (0, 40), state="inv"), xq("trace_min", "lv", (0, 40), state="inv"), le(1e-4)),
                                     xdiff(xq("crossing_time", "lv", (0, 10), state="x2", level=3), xq("crossing_time", "lv", (0, 10), state="x1", level=3), between(*P["t07_05.lag_band"]))],
                   instruments=[{"kind": "trace", "title": "Rabbits and foxes", "traces": [{"pop": "lv", "state": "x1"}, {"pop": "lv", "state": "x2"}],
                                 "overlays": [ov("ch7_lotka.csv", "t", "x1", "reference, prey", None), ov("ch7_lotka.csv", "t", "x2", "reference, predators", None)]},
                                phase("lv", "Predator-prey plane", vf=True)]),
        prediction("predict_lorenz", "Twins",
                   "Two Lorenz systems start 0.00000001 apart. After 40 time units, how far apart are they?",
                   choice(["Still about 0.00000001", "About as far apart as the attractor is wide"], 1),
                   "The tiny difference grows exponentially. By t = 40 the twins are on different sides of the attractor.",
                   extra_observe=[xq("trace_at", "lz1", state="x1", t_ms=40), xq("trace_at", "lz2", state="x1", t_ms=40)]),
        checkpoint("chaos", "Sensitive dependence",
                   [c(q("v_max", "lz1", 0, 40, state="x1"), lt(30))],
                   "The two Lorenz systems need sigma = 10, r = 28, b = 8/3 and starts that differ by 1e-8 in x1. Reload the lesson to restore them.",
                   "The state stays inside a bounded region, yet the twins drift apart: together to seven decimals at t = 10, about 6 apart at t = 40. Deterministic does not mean predictable.",
                   extra_conditions=[xm(xq("trace_min", "lz1", (0, 40), state="x1"), gt(-30)),
                                     xdiff(xq("trace_at", "lz1", state="x1", t_ms=10), xq("trace_at", "lz2", state="x1", t_ms=10), between(-1e-5, 1e-5)),
                                     xdiff(xq("trace_at", "lz1", state="x1", t_ms=40), xq("trace_at", "lz2", state="x1", t_ms=40), P["t07_05.sep40_test"])],
                   instruments=[{"kind": "trace", "title": "Twin Lorenz systems", "traces": [{"pop": "lz1", "state": "x1"}, {"pop": "lz2", "state": "x1"}]},
                                phase("lz1", "The Lorenz attractor (x1, x3)", y="x3")]),
        narrative("why_3d", "Why three dimensions?",
                  "In a plane, trajectories cannot cross. So they can only settle, cycle, or run off.\n\n"
                  "Chaos needs room to fold: at least three dimensions. The book notes that chaotic processes may occur in the brain."),
        reflection("weather", "Forecasts",
                   "Lorenz built his model for weather. What does it say about long-range forecasts?",
                   "Small measurement errors grow quickly, so detailed long-range forecasts are impossible. The overall character, the shape of the attractor, is still predictable."),
    ]
    L = lesson(slug, "Predators, prey and chaos",
               "Two famous systems beyond neurons. Lotka-Volterra predators and prey cycle with a lag, around closed orbits. The three-dimensional Lorenz system is chaotic: twins that start almost together soon go their own way.",
               misc("A deterministic system is always predictable.",
                    "If the rules contain no randomness, it seems that knowing the start lets you compute the future forever.",
                    "Chaotic systems are deterministic, yet tiny differences grow exponentially, so the long-term details cannot be predicted in practice (book p. 263). Honest caveat: statistical features, such as the shape of the attractor, remain predictable.",
                    "predict_lorenz and chaos run two Lorenz systems that differ by 1e-8 and end far apart."),
               ["See lagged oscillations in a population model.",
                "See sensitive dependence on initial conditions in a 3-D system.",
                "Explain why chaos needs at least three dimensions."],
               [LV, LZ], [ch7("262-263"), REF_STRO, "Lorenz EN (1963) Deterministic nonperiodic flow. J Atmos Sci 20:130-141."], net, rec, steps,
               ["Lotka-Volterra: predator and prey cycle, the predators lagging.",
                "A conserved quantity makes every Lotka-Volterra orbit closed.",
                "Lorenz: bounded but chaotic; tiny differences grow.",
                "Chaos needs at least three dimensions."],
               [quiz("Chaos can occur in a 2-D autonomous system.", ["True", "False"], 1,
                     "In the plane trajectories cannot cross, which rules chaos out."),
                quiz("In Lotka-Volterra the predator peak comes...", ["Before the prey peak", "After the prey peak"], 1,
                     "Foxes need many rabbits first; their numbers rise after the rabbits'.")],
               {"items": ["7.6", "7.7"], "pages": [262, 263]})
    E = extras(slug, "needs", ["t07_03_van_der_pol"], ["7.2.3"], [262, 263], equations=["7.14-7.15"],
               steps={"rabbits_foxes": {"reader_anchor": "rabbits"}, "predict_lag": {"reader_anchor": "rabbits"}, "lv_cycle": {"reader_anchor": "rabbits", "requires": [PH, "instrument:overlay"]},
                      "predict_lorenz": {"reader_anchor": "lorenz"}, "chaos": {"reader_anchor": "lorenz", "requires": [PH]},
                      "why_3d": {"reader_anchor": "why-3d"}, "weather": {"reader_anchor": "lorenz"}},
               note="The book gives no Lotka-Volterra parameters; like L-harness (book/reference/ch7_dynamics.py) we use a = c = 1, alpha = gamma = 0.5, start (2, 1).")
    R = """
# Predators, prey and chaos

The book closes its gallery of examples with two famous systems that are not neurons. They are here because they show what else dynamical systems can do.

## Rabbits and foxes {#rabbits}
Alfred Lotka and Vito Volterra described a predator and its prey:

$$ \\dot x_1 = a x_1 - \\alpha x_1 x_2, \\qquad \\dot x_2 = -c x_2 + \\gamma x_1 x_2 $$ {eq=7.14}

x₁ counts rabbits, x₂ foxes. Without foxes, rabbits multiply; without rabbits, foxes die out. Meetings, counted by the product x₁x₂, cost rabbits and feed foxes. The book gives no values, so we use a = c = 1 and α = γ = 0.5, starting with 2 rabbits and 1 fox.

The result is a cycle with a lag: rabbits boom, then foxes boom, rabbits crash, foxes crash. The quantity γx₁ − c ln x₁ + αx₂ − a ln x₂ never changes along an orbit, so each orbit closes on itself, like the linear centre.

## Twins in the Lorenz system {#lorenz}
Edward Lorenz built a three-variable model of air heated from below:

$$ \\dot x_1 = \\sigma(-x_1 + x_2), \\quad \\dot x_2 = r x_1 - x_2 - x_1 x_3, \\quad \\dot x_3 = -b x_3 + x_1 x_2 $$ {eq=7.15}

With σ = 10, r = 28 and b = 8/3 it is **chaotic**. Start two copies one hundred-millionth apart. For a while they move together. Then the difference grows exponentially, and by t = 40 they are on different wings of the attractor. Yet neither ever leaves a bounded region.

:::quote page=263 words=25
If a system is chaotic, then it is impossible to make long term predictions about the details of the system's behavior
:::
The overall character of the motion, though, stays predictable: the trajectory never leaves the butterfly-shaped attractor.

## Why three dimensions? {#why-3d}
In a plane, trajectories cannot cross. A bounded trajectory must then settle on a point or a cycle. Chaos needs space to stretch and fold without crossing, which takes at least three dimensions. The book notes that chaotic processes may occur in the brain, but the rest of the unit stays in the plane.

:::book pages=262-263
Read along: Maida, *Brain Simulation*, §7.2.3, pp. 262–263.
:::
"""
    write_lesson(U, slug, L, E, R)


# ---------------------------------------------------------------- t07_06
def t07_06():
    slug = "t07_06_linear_systems"
    spring = [("m11", 0), ("m12", 1), ("m21", -2), ("m22", 0), ("b1", 0), ("b2", 0)]
    net = {"dt_ms": DT, "seed": 1, "pops": [
        pop("lin", LO, spring + [("x1_0", 1), ("x2_0", 0)]),
        pop("saddle", LO, [("m11", 1), ("m12", 0), ("m21", 0), ("m22", -1), ("b1", 0), ("b2", 0), ("x1_0", 0.01), ("x2_0", 1)])], "projs": []}
    rec = {"duration_ms": 20.0, "probes": probes2(["lin", "saddle"])}
    knobs = [("lin", n) for n in ("m11", "m12", "m21", "m22")]
    steps = [
        narrative("matrix_form", "Write it as a matrix",
                  "A linear 2-D system is dx/dt = M x + b, with a 2 × 2 matrix M and a constant vector b. Its equilibrium, where both rates are zero, is x_eq = -M⁻¹ b.\n\n"
                  "That works when M has an inverse, which means its determinant is not zero. For the spring, b = 0 and the equilibrium is the origin."),
        narrative("eigen", "Special directions",
                  "Try solutions of the form x = ξ e^(λt). They work when M ξ = λ ξ: ξ is an eigenvector and λ an eigenvalue.\n\n"
                  "For a 2 × 2 matrix, λ = (τ ± √(τ² - 4Δ))/2. Here τ is the trace (the sum of the diagonal) and Δ the determinant."),
        prediction("predict_spring_eig", "The spring's eigenvalues",
                   "For the spring, M = [[0, 1], [-2, 0]], so τ = 0 and Δ = 2. What are the eigenvalues?",
                   choice(["±√2, both real", "±i√2, purely imaginary", "0 and 2"], 1),
                   "√(0 - 8) is imaginary, so λ = ±i√2: a pure rotation at angular speed √2, a centre. That is where cos(√2 t) came from.",
                   extra_observe=[xq("crossing_period", "lin", (0, 20), state="x1", level=0)]),
        narrative("trace_det_map", "The map of behaviours",
                  "Picture a map with τ across and Δ up. Below the horizontal axis (Δ < 0) every point is a saddle.\n\n"
                  "Above it, the parabola τ² = 4Δ separates spirals (inside) from nodes (outside). Left of the vertical axis everything is stable, right of it unstable. On the positive vertical axis sit the centres."),
        challenge("make_spiral", "Make a stable spiral",
                  "Change the matrix entries so that the simulated system spirals inward: it should keep circling but shrink.",
                  [c(q("v_max", "lin", 15, 20, state="x1"), lt(0.2))],
                  "A negative trace with τ² < 4Δ gives a stable spiral. With m22 = -0.5: τ = -0.5, Δ = 2, eigenvalues -0.25 ± 1.40i. The swing shrinks by e^(-0.25 t).",
                  hints=["Start from the spring and make the trace negative.", "Try m22 = -0.5 and keep the other entries."],
                  controls=ctl(knobs, [(p, n, -3, 3, 0.1) for p, n in knobs]),
                  solution=[ps("lin", "m22", -0.5)],
                  extra_conditions=[xm(xq("trace_min", "lin", (15, 20), state="x1"), gt(-0.2)),
                                    xm(xq("crossing_count", "lin", (0, 20), state="x1", level=0), ge(2))],
                  instruments=[phase("lin", "Your system", vf=True, fp=True)]),
        checkpoint("saddle", "A saddle",
                   [c(q("v_max", "saddle", 0, 5, state="x1"), approx(P["t07_06.saddle_vmax_lt5"], 0.002))],
                   "The saddle needs M = [[1, 0], [0, -1]] and start (0.01, 1). Reload the lesson to restore it.",
                   "Here Δ = -1 < 0: a saddle. Along x2 the state shrinks like e^(-t); along x1 it grows like e^t. From (0.01, 1), x1 reaches 1.48 by t = 5, while x2 has shrunk to 0.007.",
                   run_ms=5.0,
                   extra_conditions=[xm(xq("trace_at", "saddle", state="x1", t_ms=5), approx(P["t07_06.saddle_x1_5"], 0.002)),
                                     xm(xq("trace_at", "saddle", state="x2", t_ms=5), approx(P["t07_06.saddle_x2_5"], 1e-4))],
                   instruments=[phase("saddle", "A saddle", vf=True, fp=True)]),
        narrative("composition", "Matrices compose",
                  "Multiplying matrices means doing one transformation after another. Order matters: rotate-then-stretch is not stretch-then-rotate.\n\n"
                  "The determinant has a picture too. It is the area of the parallelogram the matrix makes from the unit square. Zero area means no inverse."),
        reflection("real_parts", "What decides stability?",
                   "Which part of the eigenvalues decides whether the system settles or blows up?",
                   "The real parts. Negative real parts mean exponential decay (stable); a positive real part means growth (unstable). Imaginary parts only add rotation."),
    ]
    L = lesson(slug, "Linear systems, eigenvalues and the trace-determinant map",
               "Write a linear 2-D system as dx/dt = M x + b. Its trace and determinant give the eigenvalues, and these classify the equilibrium as a saddle, node, spiral or centre without solving anything.",
               misc("You must solve a linear system to know how it behaves.",
                    "In school, understanding an equation usually means solving it.",
                    "The trace and determinant of M alone tell you the type: spiral, centre, node or saddle (book p. 268). Honest caveat: the exact trajectory still needs the eigenvectors and the start point.",
                    "predict_spring_eig classifies the spring from τ and Δ; make_spiral and saddle confirm the classification by simulation."),
               ["Compute the trace, determinant and eigenvalues of a 2 × 2 matrix.",
                "Classify the equilibrium from τ and Δ.",
                "Connect each class to a phase portrait."],
               [LO], [ch7("263-270, 278-280"), REF_BD, REF_STRO], net, rec, steps,
               ["dx/dt = M x + b; equilibrium x_eq = -M⁻¹ b.",
                "Eigenvalues λ = (τ ± √(τ² - 4Δ))/2.",
                "Δ < 0: saddle. Δ > 0: τ < 0 stable, τ > 0 unstable, τ = 0 centre.",
                "τ² < 4Δ: spiral; τ² > 4Δ: node."],
               [quiz("Δ < 0 means...", ["A spiral", "A saddle"], 1,
                     "A negative determinant gives two real eigenvalues of opposite signs."),
                quiz("τ < 0, Δ > 0 and τ² < 4Δ is a...", ["Stable spiral", "Unstable node"], 0,
                     "Complex eigenvalues with negative real part: an inward spiral.")],
               {"items": ["7.8", "7.15"], "figures": ["7.8", "7.9"], "pages": [263, 264, 265, 266, 267, 268, 269, 270, 278, 279, 280]})
    E = extras(slug, "needs", ["t07_02_linear_oscillator"], ["7.3", "7.3.1", "7.7", "7.7.1", "7.7.2"], [263, 280],
               figures=["7.8", "7.9"], equations=["7.16-7.44", "7.60-7.65"],
               steps={"matrix_form": {"reader_anchor": "matrix", "widget": "w_matrix2", "requires": [WUI]},
                      "eigen": {"reader_anchor": "eigen"}, "predict_spring_eig": {"reader_anchor": "eigen"},
                      "trace_det_map": {"reader_anchor": "map", "widget": "w_trace_det", "requires": [WUI],
                                        "widget_task": "place the point in each of the five named regions (saddle, stable node, stable spiral, centre, unstable spiral/node)"},
                      "make_spiral": {"reader_anchor": "map", "requires": [PH]},
                      "saddle": {"reader_anchor": "map", "requires": [PH]},
                      "composition": {"reader_anchor": "appendix", "widget": "w_matrix2", "requires": [WUI]},
                      "real_parts": {"reader_anchor": "eigen"}},
               note="Spec S4 (a widget-graded manipulation) is kept as a narrative whose text stands alone; the region task is listed as widget_task. Spec S5 'classify' is graded by simulation (rotation and decay) because the lesson format has no classify metric (NEEDS U47-3).")
    WG = {"w_trace_det": {"kind": "field2d", "title": "The trace-determinant map",
                          "caption": "Change the matrix and watch its point move on the map and its portrait change.",
                          "plane": "trace_det", "x": {"name": "x1", "label": "x1", "min": -2, "max": 2}, "y": {"name": "x2", "label": "x2", "min": -2, "max": 2},
                          "params": [{"name": "a", "label": "m11", "min": -3, "max": 3, "step": 0.1, "value": 0},
                                     {"name": "b", "label": "m12", "min": -3, "max": 3, "step": 0.1, "value": 1},
                                     {"name": "c", "label": "m21", "min": -3, "max": 3, "step": 0.1, "value": -2},
                                     {"name": "d", "label": "m22", "min": -3, "max": 3, "step": 0.1, "value": 0}],
                          "dx": "a*x1 + b*x2", "dy": "c*x1 + d*x2", "vector_field": True, "fixed_points": True,
                          "starts": [{"x": 1, "y": 0}], "draggable_starts": True, "integrate": {"dt": 0.01, "t_max": 20}},
          "w_matrix2": {"kind": "explorer", "title": "A 2 × 2 matrix",
                        "caption": "The determinant is the area of the square's image. Zero area means no inverse.",
                        "vars": [{"name": "a", "label": "a", "min": -3, "max": 3, "step": 0.1, "value": 0},
                                 {"name": "b", "label": "b", "min": -3, "max": 3, "step": 0.1, "value": 1},
                                 {"name": "c", "label": "c", "min": -3, "max": 3, "step": 0.1, "value": -2},
                                 {"name": "d", "label": "d", "min": -3, "max": 3, "step": 0.1, "value": 0}],
                        "outputs": [{"name": "det", "label": "determinant ad - bc (area)", "expr": "a*d - b*c", "digits": 3},
                                    {"name": "tr", "label": "trace a + d", "expr": "a + d", "digits": 3},
                                    {"name": "disc", "label": "discriminant τ² - 4Δ", "expr": "tr*tr - 4*det", "digits": 3},
                                    {"name": "inv11", "label": "inverse, top left", "expr": "abs(det) > 1e-9 ? d/det : 0", "digits": 3},
                                    {"name": "inv12", "label": "inverse, top right", "expr": "abs(det) > 1e-9 ? -b/det : 0", "digits": 3},
                                    {"name": "inv21", "label": "inverse, bottom left", "expr": "abs(det) > 1e-9 ? -c/det : 0", "digits": 3},
                                    {"name": "inv22", "label": "inverse, bottom right", "expr": "abs(det) > 1e-9 ? a/det : 0", "digits": 3}]}}
    R = """
# Linear systems, eigenvalues and the trace-determinant map

## Write it as a matrix {#matrix}
A linear two-dimensional system has the form

$$ \\dot x_1 = m_{11}x_1 + m_{12}x_2 + b_1, \\qquad \\dot x_2 = m_{21}x_1 + m_{22}x_2 + b_2 $$ {eq=7.16}

or, in matrix notation, **ẋ = Mx + b** (eq 7.18). The spring of Lesson t07_02 has m₁₂ = 1, m₂₁ = −2 and everything else zero. Setting ẋ = 0 gives the equilibrium x_eq = −M⁻¹b (eq 7.20), which exists and is unique when M has an inverse. Shifting the origin to x_eq removes b (eqs 7.21–7.25), so we can study ẋ = Mx.

{{widget w_matrix2}}

## Special directions {#eigen}
Guess a solution x = ξe^(λt). Substituting gives Mξ = λξ (eq 7.29): ξ must be an **eigenvector** of M and λ its **eigenvalue**. For a 2 × 2 matrix with trace τ (the sum of the diagonal) and determinant Δ = m₁₁m₂₂ − m₁₂m₂₁:

$$ \\lambda_{1,2} = \\frac{\\tau \\pm \\sqrt{\\tau^2 - 4\\Delta}}{2} $$ {eq=7.30}

For the spring, τ = 0 and Δ = 2, so λ = ±i√2. Purely imaginary eigenvalues mean pure rotation at angular speed √2: the solution cos(√2 t) of eq 7.7, derived in the book step by step (eqs 7.36–7.43).

The **real parts** sit in the exponent. Negative real parts make solutions decay, positive ones make them grow, and imaginary parts add rotation.

## The map of behaviours {#map}
The book lists every case (pp. 268–269). Drawn as a map with τ across and Δ up:

- Δ < 0: a saddle, with one positive and one negative eigenvalue.
- Δ > 0 and τ² < 4Δ: a spiral, stable if τ < 0 and unstable if τ > 0.
- Δ > 0 and τ = 0: a centre.
- Δ > 0 and τ² > 4Δ: a node, stable if τ < 0 and unstable if τ > 0.
- τ² = 4Δ: a star or a degenerate node.
- Δ = 0: a line of non-isolated fixed points.

{{widget w_trace_det}}

:::erratum page=269
In the "star" case the book writes "If there is only one eigenvalue, then the node is said to be degenerate". It means only one **eigenvector**: a repeated eigenvalue with two independent eigenvectors gives a star, with one eigenvector a degenerate node. In the next case, "If ≠ 0" should read "If τ ≠ 0".
:::

## Matrices compose {#appendix}
The chapter appendix (§7.7) recalls two facts. Multiplying matrices means applying one transformation after another, which is associative but not commutative (Fig 7.8). And the determinant is the area of the parallelogram that the matrix makes from the unit square (Fig 7.9): zero area, no inverse.

:::quote page=268 words=19
Because the real parts of the eigenvalues drive the exponential functions, they drive the asymptotic behavior of the system.
:::

The draft note on p. 266, "Is this used later?", is an editing remark and can be skipped. The appendix (§7.7) is on pp. 278–280.

:::further
- Boyce WE, DiPrima RC (1997) Elementary Differential Equations and Boundary Value Problems.
:::

:::book pages=263-270
Read along: Maida, *Brain Simulation*, §7.3–7.3.1, pp. 263–270, and the appendix §7.7, pp. 278–280.
:::
"""
    write_lesson(U, slug, L, E, R, WG)


# ---------------------------------------------------------------- t07_07
def t07_07():
    slug = "t07_07_nullclines_vdp"
    v = lambda n, x1, x2: pop(n, VDP, [("c", 3), ("x1_0", x1), ("x2_0", x2)])
    net = {"dt_ms": DT, "seed": 1, "pops": [v("vdp", 0.01, 0), v("vdp_eq", 0, 0), v("vdp_top", 0, 0.5), v("vdp_tiny", 1e-6, 0)], "projs": []}
    rec = {"duration_ms": 40.0, "probes": probes2(["vdp", "vdp_eq", "vdp_top", "vdp_tiny"])}
    NC = [phase("vdp", "Fig 7.5 re-created", nullclines=True, fp=True, vf=True, overlays=[ov("fig7_2.csv", "x1_ic0", "x2_ic0", "book, limit cycle", "7.5")])]
    steps = [
        narrative("nullclines", "Lines of no change",
                  "On a nullcline one of the two variables stops changing. On the x1-nullcline the flow is purely vertical; on the x2-nullcline it is purely horizontal.\n\n"
                  "Where the two nullclines cross, nothing changes at all. That crossing is an equilibrium."),
        prediction("predict_nullclines", "Van der Pol's nullclines",
                   "For dx1/dt = 3(x1 - x1³/3 + x2) and dx2/dt = -x1/3, which curve is the x1-nullcline?",
                   choice(["x2 = x1³/3 - x1, a cubic", "x1 = 0", "x2 = 0"], 0),
                   "Set dx1/dt = 0 and solve for x2: x2 = x1³/3 - x1. The x2-nullcline is the vertical line x1 = 0. They cross only at the origin.",
                   instruments=NC),
        checkpoint("equilibrium", "The only equilibrium",
                   [c(q("v_max", "vdp_eq", 0, 40, state="x1"), approx(0, 1e-9))],
                   "vdp_eq must start exactly at (0, 0). Reload the lesson to restore it.",
                   "Started exactly at the crossing, the state never moves: both rates are zero there. The nullclines cross only once, so (0, 0) is the only equilibrium.",
                   extra_conditions=[xm(xq("trace_min", "vdp_eq", (0, 40), state="x1"), approx(0, 1e-9)),
                                     xm(xq("trace_max", "vdp_eq", (0, 40), state="x2"), approx(0, 1e-9))],
                   instruments=NC),
        prediction("predict_direction", "Which way round?",
                   "Start at (0, 0.5), above the cubic nullcline. Is dx1/dt positive or negative there, and which way does the cycle turn?",
                   choice(["Positive: the state moves right, and the cycle turns clockwise", "Negative: the state moves left, and the cycle turns counter-clockwise"], 0),
                   "dx1/dt = 3(0 - 0 + 0.5) = 1.5 > 0, so the state moves right. On the right half dx2/dt = -x1/3 < 0, so it then moves down: clockwise.",
                   extra_observe=[xq("trace_at", "vdp_top", state="x1", t_ms=0.1)]),
        checkpoint("direction", "Clockwise",
                   [c(q("spike_count", "vdp_top", 0, 40), ge(3))],
                   "vdp_top must start at (0, 0.5). Reload the lesson to restore it.",
                   "Right first, then down: the van der Pol cycle runs clockwise, like the spring. The book says counter-clockwise; see the erratum in the reader.",
                   extra_conditions=[xm(xq("trace_at", "vdp_top", state="x1", t_ms=0.1), gt(0)),
                                     xm(xq("trace_at", "vdp_top", state="x2", t_ms=P["t07_07.t_right"]), lt(P["t07_07.x2_right_lt"]))]),
        prediction("predict_jacobian", "Linearise at the origin",
                   "The Jacobian at (0, 0) is [[3, 3], [-1/3, 0]], so τ = 3 and Δ = 1. What kind of point is it?",
                   choice(["A stable spiral", "An unstable node", "A saddle"], 1),
                   "τ² - 4Δ = 5 > 0, so λ = (3 ± √5)/2 = 2.62 and 0.38: both real and positive. Trajectories leave in every direction."),
        checkpoint("classify", "Measure the growth",
                   [c(q("v_max", "vdp", 20, 40, state="x1"), approx(P["t07_03.amp"], 0.01))],
                   "vdp must start at (0.01, 0) and vdp_tiny at (0.000001, 0). Reload the lesson to restore them.",
                   "Near the origin a tiny deviation grows about 13.7 times per time unit: e^2.62, the larger eigenvalue. Then the state settles on the limit cycle with period 8.86.",
                   extra_conditions=[xratio(xq("trace_at", "vdp_tiny", state="x1", t_ms=4), xq("trace_at", "vdp_tiny", state="x1", t_ms=3), approx(P["t07_07.growth"], P["t07_07.growth_tol"])),
                                     xm(xq("crossing_period", "vdp", (20, 40), state="x1", level=0), approx(P["t07_03.period"], 0.05))],
                   instruments=NC),
        narrative("bounded", "Pushed out, but caught",
                  "Near the origin everything is pushed away. Far out, the flow points back in.\n\n"
                  "Caught in between, trajectories circle forever on the limit cycle. A theorem for Liénard systems guarantees exactly one stable cycle."),
        reflection("hartman", "When does linearising work?",
                   "When can we trust the linear picture near an equilibrium?",
                   "When both eigenvalues have non-zero real parts (the Hartman-Grobman theorem). Then the nonlinear terms are too small near the point to change its type."),
    ]
    L = lesson(slug, "Nullclines, equilibria and the Jacobian",
               "Analyse the van der Pol system without solving it. Nullclines locate the equilibrium, the Jacobian classifies it as an unstable node, and a trapped flow forces a limit cycle.",
               misc("An unstable equilibrium means the system blows up.",
                    "In everyday language 'unstable' suggests a collapse or an explosion.",
                    "Trajectories leave the unstable point but stay bounded and settle on a limit cycle (book pp. 272-273). Honest caveat: in a linear system an unstable equilibrium does mean unbounded growth; the nonlinearity is what catches the trajectory.",
                    "classify measures the exponential escape from the origin and then the bounded cycle in the same run."),
               ["Draw nullclines and find equilibria at their crossings.",
                "Compute a Jacobian and classify the van der Pol equilibrium.",
                "Explain why an unstable node inside a trapping flow gives a limit cycle."],
               [VDP], [ch7("270-273"), REF_STRO], net, rec, steps,
               ["Nullclines are curves where one rate is zero; equilibria sit at their crossings.",
                "The Jacobian linearises the system at an equilibrium.",
                "Van der Pol's origin is an unstable node (2.62 and 0.38).",
                "Escape near the origin plus inward flow far out gives a limit cycle."],
               [quiz("Equilibria lie...", ["On one nullcline", "Where nullclines cross"], 1,
                     "Both rates must be zero, so the point must be on both nullclines."),
                quiz("Linearisation is valid when the eigenvalues have...", ["Non-zero real parts", "Zero real parts"], 0,
                     "That is the condition of the Hartman-Grobman theorem.")],
               {"items": ["7.9", "7.10"], "figures": ["7.5"], "pages": [270, 271, 272, 273]})
    E = extras(slug, "needs", ["t07_06_linear_systems", "t07_03_van_der_pol"], ["7.4", "7.4.1"], [270, 273], figures=["7.5"], equations=["7.45-7.49"],
               steps={"nullclines": {"reader_anchor": "nullclines"},
                      "predict_nullclines": {"reader_anchor": "nullclines", "requires": [PH, "instrument:nullclines"]},
                      "equilibrium": {"reader_anchor": "nullclines", "requires": [PH, "instrument:nullclines", "instrument:equilibria"]},
                      "predict_direction": {"reader_anchor": "direction"}, "direction": {"reader_anchor": "direction"},
                      "predict_jacobian": {"reader_anchor": "jacobian"},
                      "classify": {"reader_anchor": "jacobian", "requires": ["instrument:equilibria"],
                                   "readout": "unstable node (τ = 3, Δ = 1), eigenvalues 2.618 and 0.382 (bionet-analysis FixedPoint::readout)"},
                      "bounded": {"reader_anchor": "bounded"}, "hartman": {"reader_anchor": "jacobian"}},
               note="Spec S5's readout check is graded by simulation (growth factor e^λ1 per time unit) because the lesson format has no classify metric (NEEDS U47-3); the readout itself appears with L-instruments.")
    R = """
# Nullclines, equilibria and the Jacobian

Most nonlinear systems have no useful formula for their solution. Section 7.4 shows how to understand them anyway, in steps: draw the phase plane, draw the **nullclines**, find the **equilibria**, test their **stability**, and look for **bifurcations**.

## Lines of no change {#nullclines}
A nullcline is a curve on which one rate is zero. On the x₁-nullcline the flow has no horizontal part, so it crosses the curve vertically; on the x₂-nullcline it crosses horizontally. Where both nullclines meet, both rates are zero: an equilibrium.

For the van der Pol system (eq 7.11) the x₁-nullcline is the cubic

$$ x_2 = \\frac{1}{3}x_1^3 - x_1 $$ {eq=7.45}

and the x₂-nullcline is the vertical line x₁ = 0. They cross once, at the origin.

{{figure 7.5}}

## Which way round? {#direction}
Above the cubic, ẋ₁ is positive; below it, negative. Right of the line x₁ = 0, ẋ₂ is negative; left of it, positive. So at the top the flow moves right, on the right side it moves down: the cycle turns **clockwise**, just like the spring in Fig 7.1.

:::erratum page=271
The book says ẋ₁ is negative above the cubic nullcline and ẋ₂ is negative left of the vertical one, and concludes that the trajectory turns counter-clockwise. Both signs are swapped: with eq 7.11, ẋ₁ = 3(x₁ − x₁³/3 + x₂) grows with x₂, so it is positive above the cubic, and ẋ₂ = −x₁/3 is positive for x₁ < 0. The flow, and the limit cycle, run clockwise. The conclusion that trajectories stay bounded is unaffected.
:::

## Linearise at the origin {#jacobian}
Near an equilibrium, a nonlinear system behaves almost like a linear one. The matrix of that linear system is the **Jacobian**, the four partial derivatives at the equilibrium (eq 7.47). For van der Pol at the origin:

$$ J = \\begin{bmatrix} 3(1 - x_1^2) & 3 \\\\ -\\frac{1}{3} & 0 \\end{bmatrix}_{(0,0)} = \\begin{bmatrix} 3 & 3 \\\\ -\\frac{1}{3} & 0 \\end{bmatrix} $$ {eq=7.48}

τ = 3, Δ = 1 and τ² − 4Δ = 5, so λ = (3 ± √5)/2 ≈ 2.62 and 0.38 (eq 7.49): an **unstable node**. A tiny deviation grows like e^(2.62 t), about 13.7 times per time unit, which you can measure in the simulation.

The linear picture is trustworthy when both eigenvalues have non-zero real parts: the **Hartman-Grobman theorem**.

:::quote page=272 words=22
This is the case if the real parts of both eigenvalues of the coefficient matrix for the linearized system are nonzero.
:::

## Pushed out, but caught {#bounded}
Near the origin the flow pushes outward; far away it points inward. Trapped in between, a trajectory has nowhere to settle and circles forever. For Liénard systems such as van der Pol a theorem guarantees exactly one stable limit cycle (Strogatz 1994, p. 211).

:::book pages=270-273
Read along: Maida, *Brain Simulation*, §7.4 and §7.4.1, pp. 270–273, Figure 7.5.
:::
"""
    write_lesson(U, slug, L, E, R)


# ---------------------------------------------------------------- t07_08
def t07_08():
    slug = "t07_08_fhn_hopf"
    base = [("a", 0.7), ("b", 0.8), ("c", 3), ("t_ramp", 0)]
    net = {"dt_ms": DT, "seed": 1, "pops": [
        pop("fhn0", FHN, base + [("I", 0), ("ramp_rate", 0), ("x1_0", 1.3), ("x2_0", -0.62)]),
        pop("fhnm", FHN, base + [("I", -0.4), ("ramp_rate", 0), ("x1_0", 0.92), ("x2_0", -0.26)]),
        pop("ramp", FHN, base + [("I", 0), ("ramp_rate", -0.0005), ("x1_0", 1.199408), ("x2_0", -0.62426)])], "projs": []}
    rec = {"duration_ms": 1200.0, "probes": probes2(["fhn0", "fhnm", "ramp"]) + [probe("ramp", "i_in")]}
    eq0x, eq0y = P["t07_04.eq_x1"], P["t07_04.eq_x2"]
    steps = [
        narrative("fhn_recap", "Back to FitzHugh-Nagumo",
                  "In Lesson t07_04 the model rested at I = 0 and fired at I = -0.4. Now we use the tools of the last two lessons to see why.\n\n"
                  "Find the equilibrium where the nullclines cross, linearise there, and read the type from τ and Δ."),
        prediction("predict_stable", "I = 0",
                   "At I = 0 the equilibrium is (1.199, -0.624). Its Jacobian has τ ≈ -1.58 and Δ ≈ 1.35. What type is it?",
                   choice(["A stable spiral", "An unstable spiral", "A saddle"], 0),
                   "τ < 0 and τ² - 4Δ ≈ -2.9 < 0: complex eigenvalues with a negative real part. Pushed off, the state circles back in.",
                   run_ms=80.0, extra_observe=[xq("trace_min", "fhn0", (0, 40), state="x1")]),
        checkpoint("stable_at_0", "I = 0: a stable spiral",
                   [c(q("spike_count", "fhn0", 0, 80), approx(0, 0))],
                   "fhn0 needs I = 0 and start (1.3, -0.62). Reload the lesson to restore it.",
                   "Pushed off the equilibrium, the state swings past it, turns and comes back: one turn of a tightly wound inward spiral. A node would creep in without overshooting. The Jacobian there has τ ≈ -1.58 and Δ ≈ 1.35. "
                   "The book prints τ ≈ -1.34 and Δ ≈ 1.04 because of a slip in one entry; the type is the same.",
                   run_ms=80.0,
                   extra_conditions=[xm(xq("trace_at", "fhn0", state="x1", t_ms=80), approx(eq0x, 0.002)),
                                     xm(xq("trace_at", "fhn0", state="x2", t_ms=80), approx(eq0y, 0.002)),
                                     xm(xq("crossing_count", "fhn0", (0, 40), state="x1", level=1.19), approx(P["t07_08.spiral_crossings"], 0)),
                                     xm(xq("trace_min", "fhn0", (0, 40), state="x1"), approx(P["t07_08.spiral_min"], 0.002))],
                   instruments=[phase("fhn0", "Fig 7.6a re-created (I = 0)", nullclines=True, fp=True, vf=True)]),
        prediction("predict_minus04", "I = -0.4",
                   "At I = -0.4 the equilibrium moves to about (0.91, -0.26). Its Jacobian has τ ≈ 0.27 and Δ ≈ 0.86. What type is it?",
                   choice(["A stable spiral", "An unstable spiral", "A saddle"], 1),
                   "τ > 0 and τ² - 4Δ < 0: complex eigenvalues with a positive real part. The state spirals out.",
                   run_ms=100.0, observe=[q("spike_count", "fhnm", 0, 100)]),
        checkpoint("unstable_at_m04", "Unstable spiral, stable cycle",
                   [c(q("v_max", "fhnm", 0, 10, state="x1"), lt(1.0)), c(q("spike_count", "fhnm", 0, 100), ge(5))],
                   "fhnm needs I = -0.4 and start (0.92, -0.26). Reload the lesson to restore it.",
                   "Started right next to the equilibrium, the state stays close for a while, then spirals out and joins the limit cycle: period 11.23. An unstable spiral inside a stable cycle.",
                   run_ms=100.0,
                   extra_conditions=[xm(xq("crossing_period", "fhnm", (50, 100), state="x1", level=0), approx(P["t07_04.period"], 0.05))],
                   instruments=[phase("fhnm", "Fig 7.6b re-created (I = -0.4)", nullclines=True, fp=True, vf=True)]),
        prediction("predict_onset_shape", "How does firing begin?",
                   "We lower I slowly from 0. When oscillations begin, will they start tiny and grow, or appear at full size?",
                   choice(["Tiny, then growing", "Suddenly, at a large size"], 1),
                   "They appear suddenly, with x1 swinging from about +2 to -2 at once, at a finite frequency.",
                   observe=[q("first_spike_time", "ramp", 0, 1200)]),
        checkpoint("ramp", "The ramp (Fig 7.7a)",
                   [c(q("spike_count", "ramp", 0, 700), approx(0, 0)),
                    c(q("first_spike_time", "ramp", 0, 1200), approx(P["t07_08.ramp_first"], 0.5))],
                   "The ramp model needs ramp_rate = -0.0005 and the I = 0 rest state as its start. Reload the lesson to restore it.",
                   "I falls by 0.0005 per time unit. Nothing visible happens until t ≈ 915, when I ≈ -0.458. Then x1 jumps straight into full swings. "
                   "The linear Hopf point is I ≈ -0.3465; on a slow ramp the state lingers near the weakening rest point before it lets go.",
                   extra_conditions=[xm(xq("crossing_count", "ramp", (0, 900), state="x1", level=0), approx(0, 0)),
                                     xm(xq("trace_min", "ramp", (1000, 1200), state="x1"), lt(-1.5)),
                                     xm(xq("trace_at", "ramp", state="i_in", t_ms=P["t07_08.ramp_first"]), approx(P["t07_08.ramp_onset_I"], 0.003))],
                   instruments=[{"kind": "trace", "title": "Fig 7.7a re-created", "traces": [{"pop": "ramp", "state": "x1"}, {"pop": "ramp", "state": "i_in"}],
                                 "overlays": [ov("fig7_7a.csv", "t", "x1", "reference, x1", "7.7"), ov("fig7_7a.csv", "t", "I", "reference, I", "7.7")]}]),
        narrative("type2_link", "Back to Hodgkin-Huxley",
                  "Remember the Hodgkin-Huxley patch: silent at 620 pA, then suddenly 52 Hz at 630 pA. FitzHugh-Nagumo shows why.\n\n"
                  "The resting point loses stability in a Hopf bifurcation, and a large cycle with a finite frequency takes over. That is type II excitability."),
        narrative("trap", "A trap for trajectories",
                  "The Poincaré-Bendixson theorem works in the plane. Take a region with no equilibrium inside, where every trajectory crossing the edge goes in. Then a limit cycle lives inside.\n\n"
                  "For I = -0.4, draw a box around the cycle and cut a small hole around the unstable point. Every edge lets trajectories in, so a cycle must be there."),
        reflection("why_matters", "Why bifurcations matter",
                   "How does knowing the bifurcation type help a modeller choose a neuron model?",
                   "It predicts how firing starts, at zero or at a finite frequency, and how the neuron treats weak inputs. A model should share the real cell's bifurcation to behave like it."),
    ]
    L = lesson(slug, "Stability of FitzHugh-Nagumo and the Hopf bifurcation",
               "Compute the FitzHugh-Nagumo equilibria and their stability at I = 0 and I = -0.4, then watch the Hopf bifurcation happen on a slow ramp. It explains the type II jump of the Hodgkin-Huxley patch.",
               misc("Firing starts gradually: first tiny oscillations, then bigger ones.",
                    "Many quantities in nature grow smoothly from zero when a control is turned up.",
                    "At this subcritical Hopf bifurcation oscillations start suddenly at a large amplitude and a finite frequency, just like the Hodgkin-Huxley jump to about 52 Hz (book p. 276). Honest caveat: at a supercritical Hopf bifurcation, which other models have, the amplitude does grow from zero.",
                    "predict_onset_shape and ramp lower I slowly and show the jump to full-size oscillations."),
               ["Compute FitzHugh-Nagumo equilibria and their stability at two inputs.",
                "Watch the Hopf bifurcation on a slow ramp of I.",
                "Connect it to the type II onset of the Hodgkin-Huxley patch.",
                "Apply the Poincaré-Bendixson theorem."],
               [FHN], [ch7("273-277"), REF_FH, REF_STRO, REF_IZ], net, rec, steps,
               ["I = 0: stable spiral; I = -0.4: unstable spiral inside a stable limit cycle.",
                "Subcritical Hopf: sudden large oscillations at a finite frequency (type II).",
                "On a slow ramp the onset lags the linear Hopf point.",
                "Poincaré-Bendixson: a trapping region without equilibria holds a cycle."],
               [quiz("At this Hopf bifurcation the equilibrium changes from a stable spiral to...", ["A saddle", "An unstable spiral"], 1,
                     "The trace changes sign while the determinant stays positive."),
                quiz("The Hodgkin-Huxley jump to about 50 Hz is explained by...", ["A Hopf bifurcation", "A saddle-node bifurcation"], 0,
                     "Like FitzHugh-Nagumo, the HH patch loses its rest state in a Hopf bifurcation.")],
               {"items": ["7.11", "7.12", "7.13"], "figures": ["7.6", "7.7"], "pages": [273, 274, 275, 276, 277]})
    vals = [round(0.2 - 0.02 * k, 2) for k in range(71)]
    scan = checkpoint("scan", "Bifurcation diagram",
                      [], "Reload the lesson to restore the scan model.",
                      "Scanning I from 0.2 down to -1.2, the model rests until I = -0.34 and then fires with full-size swings at once: the bifurcation diagram of a subcritical Hopf point.",
                      sweep={"pop": "fhn0", "name": "I", "values": vals,
                             "y": xq("crossing_count", "fhn0", (40, 80), state="x1", level=0), "label": "oscillation (crossings of x1 = 0) vs I",
                             "conditions": [{"kind": "first_above", "level": 0.5, "test": approx(P["t07_08.scan_onset"], 0.005)},
                                            {"kind": "y_at", "x": -0.32, "test": approx(0, 0)},
                                            {"kind": "y_at", "x": P["t07_08.scan_onset"], "test": ge(3)}]},
                      run_ms=80.0, instruments=[{"kind": "bifurcation", "pop": "fhn0", "state": "x1", "window": W(40, 80)}])
    E = extras(slug, "needs", ["t07_07_nullclines_vdp", "t07_04_fhn_excitability", "t04_07_fi_type2"], ["7.4.2"], [273, 277],
               figures=["7.6", "7.7"], equations=["7.50-7.58"],
               steps={"fhn_recap": {"reader_anchor": "i0"}, "predict_stable": {"reader_anchor": "i0"}, "stable_at_0": {"reader_anchor": "i0", "requires": [PH, "instrument:nullclines", "instrument:equilibria"]},
                      "predict_minus04": {"reader_anchor": "i04"},
                      "unstable_at_m04": {"reader_anchor": "i04", "requires": [PH, "instrument:nullclines", "instrument:equilibria"]},
                      "predict_onset_shape": {"reader_anchor": "hopf"}, "ramp": {"reader_anchor": "hopf", "requires": ["instrument:overlay"]},
                      "type2_link": {"reader_anchor": "type2"},
                      "trap": {"reader_anchor": "trap", "widget": "w_trap", "requires": [WUI]},
                      "why_matters": {"reader_anchor": "type2"}},
               deferred=[{"after": "ramp", "requires": ["runner:sweep", "instrument:bifurcation"], "step": scan,
                          "why": "bionet-book-check does not execute lesson sweeps yet (NEEDS U47-1); the bifurcation panel waits for L-instruments."}],
               note="The ramp uses the L-harness reference rate (0.0005 per time unit, book/reference/out/fig7_7a.csv); the onset at I = -0.459 lies outside L-ch7's band [-0.45, -0.33] (NEEDS L-harness 4). The spec's 'classify' checks are graded by simulation (NEEDS U47-3).")
    WG = {"w_trap": {"kind": "field2d", "title": "A trapping region",
                     "caption": "Drag the box until the flow enters it along every edge. A cycle must then live inside.",
                     "plane": "state", "x": {"name": "x1", "label": "x1", "min": -5, "max": 5}, "y": {"name": "x2", "label": "x2", "min": -5, "max": 5},
                     "dx": "3*(x1 - x1^3/3 + x2 - 0.4)", "dy": "-(x1 + 0.8*x2 - 0.7)/3", "vector_field": True, "nullclines": True, "fixed_points": True,
                     "starts": [{"x": 0.95, "y": -0.25}, {"x": 3, "y": 3}], "integrate": {"dt": 0.01, "t_max": 60},
                     "region": {"x": [-2.5, 2.5], "y": [-1.5, 2.5], "draggable": True}}}
    R = """
# Stability of FitzHugh-Nagumo and the Hopf bifurcation

## I = 0: a stable spiral {#i0}
With I = 0 the x₁-nullcline is van der Pol's cubic (eq 7.45) and the x₂-nullcline is the straight line

$$ x_2 = -1.25\\,x_1 + 0.875 $$ {eq=7.50}

They cross where (1/3)x₁³ + 0.25x₁ − 0.875 = 0 (eq 7.52), at x₁ ≈ 1.199, so the equilibrium is (1.199, −0.624). The Jacobian there is

$$ J = \\begin{bmatrix} 3(1 - x_1^2) & 3 \\\\ -\\frac{1}{3} & -\\frac{0.8}{3} \\end{bmatrix} \\approx \\begin{bmatrix} -1.316 & 3 \\\\ -0.333 & -0.267 \\end{bmatrix} $$ {eq=7.53}

τ ≈ −1.58, Δ ≈ 1.35 and τ² − 4Δ < 0: a **stable spiral**. Push the state off the equilibrium and it circles back in.

{{figure 7.6}}

:::erratum page=275
In eqs 7.53 and 7.58 the lower-right entry of the Jacobian is printed as −(1/3)(0.08). The derivative of −(x₁ + 0.8x₂ − 0.7)/3 with respect to x₂ is −0.8/3 ≈ −0.267, not −0.027. So at I = 0 the book's τ ≈ −1.34, Δ ≈ 1.04 should be τ ≈ −1.58, Δ ≈ 1.35. At I = −0.4 its τ ≈ 0.51, Δ ≈ 0.99 should be τ ≈ 0.268, Δ ≈ 0.857. The equilibria and their types (stable spiral, unstable spiral) do not change. Also, eq 7.52 is printed as "x³ + 0.25x − 0.875"; the cubic term is (1/3)x³.
:::

## I = −0.4: an unstable spiral {#i04}
The input shifts the cubic up by 0.4 (eq 7.55). The equilibrium moves to (0.907, −0.258), where τ ≈ 0.268 > 0 and τ² − 4Δ < 0: an **unstable spiral**. A state started next to it spirals out, slowly at first, until it joins the limit cycle.

## The Hopf bifurcation {#hopf}
Somewhere between I = 0 and I = −0.4 the trace of the Jacobian changes sign while Δ stays positive: the pair of complex eigenvalues crosses into the right half-plane. This is a **Hopf bifurcation**. For FitzHugh-Nagumo it happens at I ≈ −0.3465.

Lower I slowly and watch x₁ (Fig 7.7a). Nothing visible happens, then x₁ suddenly swings between about +2 and −2 at a finite frequency. The oscillation does not grow from zero. The book calls this a **subcritical** Hopf bifurcation.

{{figure 7.7}}

:::quote page=276 words=17
the amplitude of the oscillations does not gradually increase from zero but, instead starts with a finite amplitude
:::

On a slow ramp the jump comes later than the linear Hopf point: at a rate of 0.0005 per time unit it appears near I = −0.458 (the reference program of the harness finds −0.459). While the rest point is only weakly unstable, the state lingers near it for a long time. The book's "below −0.4" is about right for its ramp; the exact value depends on the ramp speed.

## Back to Hodgkin-Huxley {#type2}
The Hodgkin-Huxley patch did the same: silent at 620 pA, then about 52 Hz at 630 pA. Its rest state also disappears in a Hopf bifurcation, and the cycle that takes over has a finite size and frequency. That is **type II excitability**.

## A trap for trajectories {#trap}
The **Poincaré-Bendixson theorem** (planar systems only) says: if a closed region contains no equilibrium and every trajectory crossing its boundary enters it, then a limit cycle lives inside. For I = −0.4, take a large box around the cycle and cut out a small disc around the unstable spiral. The flow enters everywhere along the edges, so a cycle must exist.

{{widget w_trap}}

:::erratum page=276
The paragraph on the Poincaré-Bendixson theorem says "the case I = 0.4". It means I = −0.4, the case with the unstable equilibrium (Fig 7.7b uses I = −0.4).
:::

:::book pages=273-277
Read along: Maida, *Brain Simulation*, §7.4.2, pp. 273–277, Figures 7.6 and 7.7.
:::
"""
    write_lesson(U, slug, L, E, R, WG)


# ---------------------------------------------------------------- t07_09
def t07_09():
    slug = "t07_09_izhikevich_hybrid"
    rs = [("c_m", 100), ("v_rest", -60), ("v_thresh", -40), ("k", 0.7), ("a", 0.03), ("b", -2), ("c", -50), ("d", 100), ("v_peak", 35)]
    net = {"dt_ms": 0.1, "seed": 1, "pops": [pop("rs51", IZ, rs + [("i_e", 51)]), pop("rs52", IZ, rs + [("i_e", 52)]), pop("rs55", IZ, rs + [("i_e", 55)])], "projs": []}
    rec = {"duration_ms": 3000.0, "probes": [probe("rs51", "v"), probe("rs52", "v"), probe("rs55", "v"), probe("rs55", "u")]}
    PL = [phase("rs55", "The (V, U) plane", nullclines=True, fp=True, vf=True, x="v", y="u")]
    steps = [
        narrative("hybrid", "Smooth, then jump",
                  "Like the integrate-and-fire neuron, Izhikevich's model runs smoothly, then jumps at a spike. When V reaches its peak, V is reset and U is bumped up.\n\n"
                  "Unlike integrate-and-fire, its smooth part has the right shape near threshold. So it starts firing the way real cells do."),
        narrative("planes", "The phase plane",
                  "In the (V, U) plane the V-nullcline is a parabola and the U-nullcline is a straight line. Where they cross lie a rest point and a 'threshold' saddle.\n\n"
                  "A spike runs off to V_peak and jumps back to (c, U + d). Then the flow carries the state round again.",
                  instruments=PL),
        prediction("predict_rheobase", "When do the crossings vanish?",
                   "For the regular-spiking cell, with x = V - V_rest, the two nullclines cross where 0.7 x² - 12 x + I = 0. Up to which current I (in pA) do crossings exist?",
                   numeric(51.4, 1, "pA"),
                   "Crossings exist while the discriminant 144 - 2.8 I is not negative, so up to I = 51.4 pA. Above it the rest point and the saddle merge and vanish: a saddle-node bifurcation."),
        checkpoint("onset", "Slow onset",
                   [c(q("spike_count", "rs51", 0, 3000), approx(0, 0)),
                    c(q("mean_rate", "rs52", 1000, 3000), approx(P["t07_09.rate52"], 0.5)),
                    c(q("mean_rate", "rs55", 1000, 3000), approx(P["t07_09.rate55"], 0.5))],
                   "The three cells need i_e = 51, 52 and 55 pA with the regular-spiking parameters. Reload the lesson to restore them.",
                   "51 pA: rest. 52 pA: one spike per second. 55 pA: three per second. Just above 51.4 pA the cell fires as slowly as you like: type I, the opposite of the Hodgkin-Huxley jump.",
                   instruments=[{"kind": "raster", "pops": ["rs51", "rs52", "rs55"]}] + PL),
        manipulation("resonator", "Change b",
                     "Set b = +0.5 for the 55-pA cell. The U-nullcline now tilts the other way. Does the cell still fire?",
                     [pe("rs55", "b", 0.5, 0.01)],
                     "It stops firing and rests at -55 mV. With b = +0.5 the crossings exist while 0.7 x² - 14.5 x + I = 0 has solutions, which is up to about 75 pA. The parameters a and b decide where and how firing starts.",
                     conditions=[c(q("spike_count", "rs55", 0, 3000), approx(0, 0))],
                     controls=ctl([("rs55", "b")], [("rs55", "b", -3, 3, 0.5)]),
                     extra_conditions=[xm(xq("trace_last", "rs55", (2900, 3000)), approx(P["t07_09.res_rest"], 0.05))],
                     instruments=PL),
        narrative("further", "Where to go next",
                  "To go further, the book suggests Strogatz for dynamical systems in general, and Wilson for examples from neuroscience.\n\n"
                  "Izhikevich's Dynamical Systems in Neuroscience is the deep dive. Boyce and DiPrima cover differential equations."),
        reflection("choose_by_dynamics", "Picking by dynamics",
                   "In one sentence each, how do integrate-and-fire, the Izhikevich RS cell and Hodgkin-Huxley start firing as the current rises?",
                   "Integrate-and-fire: at rheobase, at an arbitrarily low rate, because of a threshold rule. Izhikevich RS: a saddle-node bifurcation, also at an arbitrarily low rate (type I). Hodgkin-Huxley: a Hopf bifurcation, at a sudden finite rate (type II)."),
    ]
    L = lesson(slug, "The Izhikevich model as a hybrid dynamical system",
               "Read Izhikevich's simple model as a hybrid system: a smooth flow plus a reset. Its rest point and threshold saddle merge at rheobase, so the cell can start firing arbitrarily slowly, unlike Hodgkin-Huxley.",
               misc("All spiking models start firing the same way.",
                    "Every model in this course ends up firing faster when the current rises, so their onsets seem alike.",
                    "The Izhikevich RS cell starts at arbitrarily low rates (a saddle-node on an invariant circle, type I), while Hodgkin-Huxley and FitzHugh-Nagumo jump to a finite rate (Hopf, type II). Honest caveat: with other values of a and b the same Izhikevich equations can behave like a type II resonator.",
                    "predict_rheobase and onset show the RS cell firing at 1 Hz just above its saddle-node point; resonator shows that the parameters a and b move the onset."),
               ["Draw the Izhikevich phase plane with its parabola and line nullclines and the reset jumps.",
                "Find the rheobase as the current where rest point and saddle merge (saddle-node).",
                "Contrast its slow onset (type I) with FitzHugh-Nagumo and Hodgkin-Huxley (type II)."],
               [IZ], [ch7("277-278"), REF_IZ, REF_STRO, REF_WIL, REF_BD], net, rec, steps,
               ["Hybrid model: a smooth flow plus a reset.",
                "Parabolic V-nullcline and straight U-nullcline.",
                "Rest and saddle merge at rheobase: saddle-node, type I.",
                "a and b decide integrator or resonator behaviour."],
               [quiz("The RS cell's rheobase in this model is about...", ["51 pA", "630 pA"], 0,
                     "The discriminant 144 - 2.8 I vanishes at I = 51.4 pA."),
                quiz("A saddle-node onset allows...", ["Arbitrarily slow firing", "Only fast firing"], 0,
                     "Near the merged point the state lingers for a long time, so the period can be as long as you like.")],
               {"items": ["7.14"], "pages": [277, 278]})
    E = extras(slug, "needs", ["t07_08_fhn_hopf", "t02_10_izhikevich_model"], ["7.5", "7.6"], [277, 278], equations=["7.59"],
               steps={"hybrid": {"reader_anchor": "hybrid"}, "planes": {"reader_anchor": "plane", "requires": [PH, "instrument:nullclines", "instrument:reset_lines"]},
                      "predict_rheobase": {"reader_anchor": "rheobase"}, "onset": {"reader_anchor": "rheobase"},
                      "resonator": {"reader_anchor": "resonator", "requires": [PH]},
                      "choose_by_dynamics": {"reader_anchor": "compare"}, "further": {"reader_anchor": "further"}},
               labs=["13_book_ch7_dynamics"], note="Uses book.izhikevich2007 (L-ch2, Table 2.1 RS values) in physical units; the dimensionless form of eq 7.59 (optional book.izh_dimensionless) is not needed. Spec 'runs' (i_e 51, 52, 55) is three populations.")
    R = """
# The Izhikevich model as a hybrid dynamical system

## Smooth, then jump {#hybrid}
The book ends with Izhikevich's simple model in dimensionless form:

$$ \\dot x_1 = x_1^2 - x_2 + I, \\qquad \\dot x_2 = a(b x_1 - x_2), \\qquad \\text{if } x_1 \\ge 1:\\; x_1 \\leftarrow c,\\; x_2 \\leftarrow x_2 + d $$ {eq=7.59}

It is a **hybrid** system: a smooth flow plus a discrete jump, like the integrate-and-fire neuron. The difference is where the jump happens. The integrate-and-fire neuron jumps at threshold; the Izhikevich neuron climbs over its own threshold smoothly and is reset only at the peak of the spike.

:::quote page=277 words=14
Its advantage over an I/F neuron is that it captures the bifurcation properties of the spike generation mechanism.
:::

Here we use the version with physical units from Unit 2 (`book.izhikevich2007`, regular-spiking values of Table 2.1): C V̇ = k(V − V_rest)(V − V_thresh) − U + I and U̇ = a(b(V − V_rest) − U).

## The phase plane {#plane}
In the (V, U) plane the V-nullcline, U = k(V − V_rest)(V − V_thresh) + I, is a **parabola**. The U-nullcline, U = b(V − V_rest), is a **straight line**. For small inputs they cross twice: a stable rest point and a saddle that acts as the threshold. A spike leaves the plane through V_peak and re-enters at (c, U + d).

## When do the crossings vanish? {#rheobase}
Write x = V − V_rest and use the RS values: k = 0.7, V_thresh − V_rest = 20 and b = −2. Then the crossings satisfy 0.7x² − 12x + I = 0. They exist while 144 − 2.8I ≥ 0, that is up to I = 51.4 pA. At that current the rest point and the saddle merge and disappear: a **saddle-node bifurcation**. Just above it, the state passes slowly through the place where the two used to be, so the cell can fire at any low rate: 1 spike per second at 52 pA, 3 per second at 55 pA. That is **type I** excitability.

## Change a and b {#resonator}
The book notes that a and b decide whether the neuron is an **integrator** or a **resonator**, and c and d shape the reset. Make b positive (+0.5) and the line tilts the other way: now the crossings survive up to about 75 pA, and 55 pA no longer fires.

## Three models, three onsets {#compare}
- **Integrate-and-fire:** a threshold rule; firing can start at any low rate.
- **Izhikevich RS:** a saddle-node bifurcation; firing can start at any low rate (type I).
- **Hodgkin-Huxley and FitzHugh-Nagumo:** a Hopf bifurcation; firing starts suddenly at a finite rate (type II).

## Where to go next {#further}
The book suggests four books (§7.6). Boyce and DiPrima cover differential equations, and Wilson brings neuroscience examples. Strogatz treats nonlinear dynamics in general. Izhikevich tells the full story of how neurons start to fire.

:::further
- Boyce WE, DiPrima RC (1997) Elementary Differential Equations and Boundary Value Problems.
- Wilson HR (1999) Spikes, Decisions, and Actions.
- Strogatz SH (1994) Nonlinear Dynamics and Chaos.
- Izhikevich EM (2007) Dynamical Systems in Neuroscience.
:::

For more practice, open the lab lesson *Two neurons, one spring* (`lessons/13_book_ch7_dynamics`).

:::book pages=277-278
Read along: Maida, *Brain Simulation*, §7.5–7.6, pp. 277–278.
:::
"""
    write_lesson(U, slug, L, E, R)


ALL = [t07_01, t07_02, t07_03, t07_04, t07_05, t07_06, t07_07, t07_08, t07_09]

if __name__ == "__main__":
    for f in ALL:
        f()
