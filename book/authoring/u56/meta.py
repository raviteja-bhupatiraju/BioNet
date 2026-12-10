"""Write meta.json for every lesson of units 1-2 (plan labels, anchors, widgets, requires, figures, pins)."""
import json, os, sys
from lib import TUT

CORE = "/mnt/c/code/BioNet-tut-core/tutorial/figures.json"

# lesson -> (unit dir, tier, needs, prerequisites, labs, steps{id: {plan, anchor, widgets, requires, note}})
L = {}


def lesson(lid, unit, tier, prereq, steps, needs=(), labs=(), seed_count=None):
    L[lid] = dict(unit=unit, tier=tier, needs=list(needs), prereq=prereq, labs=list(labs), steps=steps, seed_count=seed_count)


def s(plan=None, anchor=None, widgets=None, requires=None, note=None):
    d = {}
    if plan:
        d["plan"] = plan if isinstance(plan, list) else [plan]
    if anchor:
        d["reader_anchor"] = anchor
    if widgets:
        d["widgets"] = widgets
    if requires:
        d["requires"] = requires
    if note:
        d["note"] = note
    return d


U1, U2 = "u01_brain_as_computer", "u02_idealized_neurons"
lesson("t01_01_computing_element", U1, "R0j", ["t00_01_welcome"], {
    "parts": s("S1", "parts", ["w_neuron"]), "numbers": s("S2", "numbers", ["w_scale"]),
    "predict_spike_size": s("S3", "all-or-none"), "all_or_none": s("S4", "all-or-none"),
    "below_threshold": s("S5", "threshold"), "trigger_zone": s("S6", "threshold"), "why_rate": s("S7", "code")})
lesson("t01_02_synapse_dale", U1, "R0", ["t01_01_computing_element"], {
    "cleft": s("S1", "cleft"), "predict_sign": s("S2", "sign"), "epsp_ipsp": s("S3", "sign"), "dale": s("S4", "dale"),
    "predict_learning_sign": s("S5", "dale"),
    "weaker_not_negative": s(None, "dale", note="Added manipulation: the strength control stops at zero (makes S5 experimental)."),
    "ltp_ltd_preview": s("S6", "plasticity"), "ann_vs_brain": s("S7", "plasticity")})
lesson("t01_03_speed_limits", U1, "R0", ["t01_01_computing_element"], {
    "slow_parts": s("S1", "slow"), "predict_ceiling": s("S2", "ceiling"), "ceiling": s("S3", "ceiling"), "move_ceiling": s("S4", "ceiling"),
    "predict_reading_time": s("S5", "reading"), "crowd_reads_fast": s("S6", "reading"), "threshold_unit": s("S7", "threshold-unit"),
    "hundred_steps": s("S8", "hundred-steps")})
lesson("t01_04_cortex_map", U1, "R0", ["t01_01_computing_element"], {
    "sheets": s("S1", "sheets"), "areas": s("S2", "areas"), "layers": s("S3", "layers"), "pyramidal": s("S4", "pyramidal"),
    "predict_feedforward": s("S5", "connections"), "two_areas": s("S6", "connections"), "networks": s("S7", "networks"),
    "binding": s("S8", "networks")})
lesson("t01_05_columns_maps", U1, "R0", ["t01_04_cortex_map"], {
    "columns": s("S1", "columns"), "minicolumns": s("S2", "minicolumns"), "predict_no_brakes": s("S3", "inhibition"),
    "balanced": s("S4", "inhibition"), "no_brakes": s("S5", "inhibition"), "maps": s("S6", "maps"),
    "center_surround": s("S7", "receptive-fields"),
    "explore_rf": s(None, "receptive-fields", ["w_receptive_field"], ["widget:explorer"], "Plan S7 widget W-receptive-field as an explorer step; hidden until the tutorial UI has widgets."),
    "why_columns": s("S8", "columns")})
lesson("t01_06_population_code", U1, "R0", ["t01_03_speed_limits"], {
    "slow_but_many": s(None, "snapshot", note="Added opening narrative (teaching shape: first step narrative)."),
    "predict_snapshot": s("S1", "snapshot"), "snapshot_rate": s("S2", "snapshot"), "adrian": s("S3", "adrian"),
    "predict_curve": s("S4", "adrian"), "adrian_curve": s("S5", "adrian"), "codes": s("S6", "codes"), "sigmoid": s("S7", "codes")})
lesson("t01_07_learning_memory", U1, "R0", ["t01_02_synapse_dale"], {
    "hebb": s("S1", "hebb"), "predict_who_learns": s("S2", "timing"), "learned": s("S3", "timing"), "no_teacher": s("S4", "timing"),
    "ltp_history": s("S5", "ltp"), "associative_memory": s("S6", "memory"),
    "explore_memory": s(None, "memory", ["w_outer_product"], ["widget:stepper"], "Plan S6 widget W-outer-product; hidden until the tutorial UI has widgets."),
    "model_neuron": s("S7", "model-neurons"), "use_vs_cause": s("S8", "timing")})

lesson("t02_01_charge_ohm", U2, "R0", ["t01_01_computing_element"], {
    "charge_current": s("S1", "charge"), "ohm": s("S2", "ohm"),
    "explore_ohm": s(None, "ohm", ["w_ohm"], ["widget:explorer"], "Plan S2 widget W-ohm; hidden until the tutorial UI has widgets."),
    "predict_ohm": s("S3", "ohm"), "ohm_check": s("S4", "ohm"), "predict_parallel": s("S5", "parallel"), "double_area": s("S6", "parallel"),
    "half_area": s("S7", "parallel"), "area_conductance": s("S8", "parallel")})
lesson("t02_02_membrane_capacitor", U2, "R0", ["t02_01_charge_ohm"], {
    "plates": s("S1", "plates"), "q_cv": s("S2", "q-cv", ["w_capacitor"]), "predict_slope": s("S3", "slope"), "slope_check": s("S4", "slope"),
    "bigger_c": s("S5", "slope"), "rest": s("S6", "rest"), "why_slow": s("S7", "slope")})
lesson("t02_03_rc_discharge", U2, "R0j", ["t02_02_membrane_capacitor"], {
    "kirchhoff": s("S1", "kirchhoff", ["w_rc_decay"]), "predict_one_tau": s("S2", "decay"), "decay": s("S3", "decay"),
    "double_r": s("S4", "decay"), "match_tau": s("S5", "fit"), "negative_start": s("S6", "decay"), "erratum": s("S7", "erratum"),
    "fraction": s("S8", "decay")}, labs=["10_book_ch2"])
lesson("t02_04_rc_battery", U2, "R0j", ["t02_03_rc_discharge"], {
    "battery": s("S1", "battery"), "predict_63": s("S2", "charging"), "charge_curve": s("S3", "charging"),
    "same_end_slower": s("S4", "two-jobs"), "shift_only": s("S5", "two-jobs"), "predict_above": s("S6", "start-above"),
    "start_above": s("S6", "start-above"), "two_roles": s("S7", "two-jobs")}, labs=["10_book_ch2"])
lesson("t02_05_if_neuron", U2, "R0", ["t02_04_rc_battery"], {
    "if_circuit": s("S1", "circuit"), "if_equation": s("S2", "equation"), "predict_fire_150": s("S3", "saturation"),
    "saturation": s("S4", "saturation"), "predict_rheobase": s("S5", "rheobase"), "around_rheobase": s("S6", "rheobase"),
    "sign_convention": s("S7", "sign"), "integrator": s("S8", "equation")})
lesson("t02_06_reset_refractory", U2, "R0", ["t02_05_if_neuron"], {
    "reset": s("S1", "reset"), "predict_first": s(None, "reset", note="Added prediction before the first graded step."),
    "clamp": s("S2", "clamp"), "predict_tref0": s("S3", "rate"), "tref_sweep": s("S4", "rate"), "two_ways": s("S5", "two-ways"),
    "explore_refractory": s(None, "two-ways", ["w_refractory"], ["widget:explorer"], "Plan S5 widget W-refractory; hidden until the tutorial UI has widgets."),
    "which_method": s("S6", "two-ways")})
lesson("t02_07_isi_fi", U2, "R0", ["t02_06_reset_refractory"], {
    "derive": s("S1", "isi-formula", ["w_isi"]), "predict_tau": s("S2", "isi-tau"), "isi_tau": s("S3", "isi-tau"),
    "isi_2tau": s("S4", "isi-tau"), "add_tref": s("S5", "f-i"), "predict_fi_shape": s("S6", "f-i"), "fi_two_curves": s("S6", "f-i"),
    "fi_sweep": s("S6", "f-i", requires=["feature:sweep", "instrument:sweep_curve"], note="In-lesson sweep; hidden until the app runs sweeps and draws the curve."),
    "fig27_note": s("S7", "fig-2-7"), "irregular": s("S8", "irregular"), "invert": s("S9", "f-i")}, labs=["10_book_ch2"])
lesson("t02_08_euler_methods", U2, "R0j", ["t02_07_isi_fi"], {
    "why_numeric": s("S1", "why-numeric"), "forward_euler": s("S2", "forward-euler"),
    "explore_euler": s(None, "forward-euler", ["w_euler_geometry"], ["widget:stepper"], "Plan S2 widget W-euler-geometry; hidden until the tutorial UI has widgets."),
    "exp_euler": s("S3", "exp-euler"), "predict_who_early": s("S4", "accuracy"), "spike_times": s("S5", "accuracy"),
    "predict_smaller": s("S6", "accuracy"), "smaller_step": s("S6", "accuracy"), "real_units_step": s("S7", "exp-euler"),
    "when_fe": s("S8", "accuracy")})
lesson("t02_09_units_limits", U2, "R0j", ["t02_07_isi_fi"], {
    "units": s("S1", "units", ["w_units"]), "predict_tau56": s("S2", "units"), "predict_vinf": s("S3", "units"),
    "real_units": s("S4", "units"), "too_simple": s("S5", "limits"), "predict_patterns": s("S6", "limits"),
    "teaser_patterns": s("S6", "limits"), "cost": s("S7", "cost"), "choose_model": s("S8", "cost")})
lesson("t02_10_izhikevich_model", U2, "R0j", ["t02_09_units_limits"], {
    "two_variables": s("S1", "model"), "reset_rule": s("S2", "reset"), "predict_rs": s("S3", "types"), "rs": s("S4", "types"),
    "predict_ib": s("S5", "types"), "ib": s("S6", "types"), "ch": s("S7", "types"), "make_burster": s("S8", "c-and-d"),
    "no_refractory": s("S9", "reset"), "parameters_meaning": s("S10", "c-and-d")}, labs=["10_book_ch2"])
lesson("t02_11_izh_program_stepsize", U2, "R0j", ["t02_10_izhikevich_model"], {
    "program": s("S1", "program", ["w_step_through"]), "padding": s("S2", "padding"),
    "two_orders": s(None, "update-order", note="Added: two cells with the two update orders (Table 2.2 matches the simultaneous update)."),
    "predict_dt1": s("S3", "step-size"), "fine_step": s("S4", "step-size"), "coarse_step": s("S4", "step-size"),
    "hybrid": s("S5", "hybrid"),
    "instability": s("S6", "instability", note="Plan S6 as a narrative: expected_error runs are not expressible yet (NEEDS TC2)."),
    "trust": s("S7", "instability")})
lesson("t02_12_poisson_trains", U2, "R0", ["t02_07_isi_fi"], {
    "point_process": s("S1", "point-process"), "algorithm": s("S2", "coin"),
    "explore_coin": s(None, "coin", ["w_coin"], ["widget:stepper"], "Plan S2 widget W-coin; hidden until the tutorial UI has widgets."),
    "predict_cv": s("S3", "cv"), "poisson_stats": s("S4", "cv"), "in_vivo": s("S5", "in-vivo"),
    "refractory_poisson": s("S6", "dead-time", note="Plan S6 told as a narrative; the simulated step needs book.poisson_ref (L-stoch), drafted in docs/NEEDS.md."),
    "inhomogeneous": s("S7", "changing-rate", note="Plan S7 told as a narrative; the simulated step needs book.poisson_inhom (L-stoch), drafted in docs/NEEDS.md."),
    "why_poisson": s("S8", "in-vivo")}, needs=["L-stoch"])
lesson("t02_13_linear_ode", U2, "R0", ["t02_04_rc_battery"], {
    "simple_form": s("S1", "one-form"), "solution": s("S2", "solution"),
    "explore_linear": s(None, "solution", ["w_linear_ode"], ["widget:explorer"], "Plan S2 widget W-linear-ode; hidden until the tutorial UI has widgets."),
    "predict_ab": s("S3", "fixed-point"), "formula_check": s("S4", "fixed-point"), "further_reading": s("S5", "further"),
    "positive_a": s("S6", "solution")})

SKIP_PREFIX = ("setup ", "control ", "set ", "dt_ms", "sweep:")


def pins_for(lid, dump, julia):
    out = []
    d = dump.get(lid)
    if not d:
        return out
    for st in d["steps"]:
        for desc, m, ok in st["conditions"]:
            if m is None or desc.startswith(SKIP_PREFIX) or "applied" in desc:
                continue
            out.append({"step": st["id"], "condition": desc, "value": round(m, 6), **({"tol": 0.001} if julia else {})})
    return out


def main(dump_path=None):
    figs = json.load(open(CORE))["figures"]
    dump = json.load(open(dump_path)) if dump_path else {}
    for lid, m in L.items():
        lj = json.load(open(os.path.join(TUT, m["unit"], lid, "lesson.json")))
        julia = lj.get("engine") == "julia"
        ids = [st["id"] for st in lj["steps"]]
        steps = {k: dict(v) for k, v in m["steps"].items()}
        assert set(steps) == set(ids), (lid, set(steps) ^ set(ids))
        # figures from figures.json targets
        for f in figs:
            for t in f.get("targets", []):
                if t["lesson"] != lid:
                    continue
                for lab in t.get("steps", []):
                    for sid, sm in steps.items():
                        if lab in sm.get("plan", []):
                            sm.setdefault("figures", [])
                            if f["figure"] not in sm["figures"]:
                                sm["figures"].append(f["figure"])
        steps = {sid: steps[sid] for sid in ids}
        meta = {"schema": 1, "lesson": "bionet.tutorial." + lid, "tier": m["tier"], "needs": m["needs"],
                "prerequisites": m["prereq"], "requires": [], "labs": m["labs"]}
        if m["seed_count"]:
            meta["seed_count"] = m["seed_count"]
        meta["steps"] = steps
        meta["pins"] = pins_for(lid, dump, julia)
        with open(os.path.join(TUT, m["unit"], lid, "meta.json"), "w", newline="\n") as f:
            json.dump(meta, f, indent=2, ensure_ascii=False)
            f.write("\n")


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else None)
    print("ok")
