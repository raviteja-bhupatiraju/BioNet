"""Step id -> plan labels (docs/plans/tutorial.md §5 and §7 scripts)."""
def _p(**kw):
    return {k: ([v] if isinstance(v, str) else v) for k, v in kw.items()}
PLANS = {
 "t04_01_patch_model": _p(idealized_vs_conductance="S1", compartment="S2", predict_rest="S3", rest="S4", no_threshold="S5", tradeoff="S6"),
 "t04_02_resting_nernst": _p(diffusion_drift="S1", nernst="S2", predict_ek="S3", predict_ena="S4", nernst_component="S5", predict_rest_shift="S6", rest_vs_ek="S7", pump="S8", log_ratio="S9"),
 "t04_03_ap_story": _p(terms="S1", predict_steps="S2", threshold_like="S3", feedback="S4", gate_order="S5", single_pulse="S6", refractory="S7", temperature="S8"),
 "t04_04_hh_circuit": _p(five_branches="S1", per_area="S2", gates="S3", predict_no_na="S4", no_na="S5", predict_k_change="S6", k_effects="S7", fitted="S8", q10="S9"),
 "t04_05_gating_curves": _p(steady_form="S1", predict_minf_rest="S2", fig46="S3", predict_fast_slow="S4", flow="S5", vclamp_points="S6", vclamp_sweep="S6", why_pulse="S7"),
 "t04_06_hh_numerics": _p(recipe="S1", zero_over_zero="S2", stagger="S3", predict_match="S4", book_vs_rk4="S5", book_vs_matlab="S5", rheobase_book="S6", shifted_zero="S7", verify="S8"),
 "t04_07_fi_type2": _p(predict_onset="S1", onset_jump="S2", triple="S3", predict_lif_slow="S4", lif_slow="S5", fi_sweep="S6", why_type2="S7"),
 "t04_08_hh_review": _p(predict_rank="S1", three_models="S2", costs="S3", reading="S4", choose="S5"),
 "t07_01_state_space": _p(state="S1", field="S2", predict_path="S3", trajectory="S4", no_crossing="S5", why_2d="S6"),
 "t07_02_linear_oscillator": _p(two_first_order="S1", predict_period="S2", fig71="S3", fig71_overlay="S3", centre="S4", predict_push="S5", damping="S6", neuron_link="S7"),
 "t07_03_van_der_pol": _p(negative_damping="S1", predict_converge="S2", limit_cycle="S3", attractor="S4", kick="S5", heart="S6"),
 "t07_04_fhn_excitability": _p(excitable="S1", predict_two_I="S2", rest="S3", fire="S4", bifurcation="S5", find_edge="S6", rest_is_equilibrium="S7"),
 "t07_05_other_systems": _p(rabbits_foxes="S1", lv_cycle="S2", predict_lorenz="S3", chaos="S4", why_3d="S5", weather="S6"),
 "t07_06_linear_systems": _p(matrix_form="S1", eigen="S2", predict_spring_eig="S3", trace_det_map="S4", make_spiral="S5", saddle="S6", composition="S7", real_parts="S8"),
 "t07_07_nullclines_vdp": _p(nullclines="S1", predict_nullclines="S2", equilibrium="S3", predict_jacobian="S4", classify="S5", bounded="S6", hartman="S7"),
 "t07_08_fhn_hopf": _p(stable_at_0="S1", predict_minus04="S2", unstable_at_m04="S3", predict_onset_shape="S4", ramp="S5", scan="S6", type2_link="S7", trap="S8", why_matters="S9"),
 "t07_09_izhikevich_hybrid": _p(hybrid="S1", planes="S2", predict_rheobase="S3", onset="S4", resonator="S5", choose_by_dynamics="S6", further="S7"),
}
