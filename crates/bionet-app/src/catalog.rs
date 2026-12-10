//! Component catalog: lookup, palette entries, didactic completeness, ports.
use crate::builtin::builtin_components;
use bionet_core::ir::{ComponentIr, Didactic, Kind, PortDecl};
use bionet_core::ports::PortDir;

pub struct Catalog {
    comps: Vec<ComponentIr>,
}

impl Catalog {
    pub fn new(comps: Vec<ComponentIr>) -> Self {
        Catalog { comps }
    }
    pub fn builtin() -> Self {
        Catalog::new(builtin_components())
    }
    pub fn get(&self, id: &str) -> Option<&ComponentIr> {
        self.comps.iter().find(|c| c.id == id)
    }
    pub fn all(&self) -> &[ComponentIr] {
        &self.comps
    }
    pub fn population_kinds(&self) -> impl Iterator<Item = &ComponentIr> {
        self.comps.iter().filter(|c| matches!(c.kind, Kind::Neuron | Kind::Input))
    }
    pub fn synapses(&self) -> impl Iterator<Item = &ComponentIr> {
        self.comps.iter().filter(|c| c.kind == Kind::Synapse)
    }
    pub fn port(&self, comp: &str, name: &str) -> Option<&PortDecl> {
        self.get(comp)?.ports.iter().find(|p| p.name == name)
    }
    pub fn ports(&self, comp: &str, dir: PortDir) -> Vec<&PortDecl> {
        self.get(comp).map(|c| c.ports.iter().filter(|p| p.dir == dir).collect()).unwrap_or_default()
    }
    pub fn first_probe_state(&self, comp: &str) -> Option<&str> {
        self.get(comp)?.states.first().map(|s| s.name.as_str())
    }
}

/// Names of empty required didactic fields, in a fixed order.
pub fn missing_didactic(d: &Didactic) -> Vec<&'static str> {
    let mut v = Vec::new();
    if d.one_sentence.trim().is_empty() {
        v.push("one_sentence");
    }
    if d.paragraph.trim().is_empty() {
        v.push("paragraph");
    }
    if d.derivation.trim().is_empty() {
        v.push("derivation");
    }
    if d.grounding.trim().is_empty() {
        v.push("grounding");
    }
    if d.references.is_empty() {
        v.push("references");
    }
    if d.status.trim().is_empty() {
        v.push("status");
    }
    v
}

pub fn is_finished(d: &Didactic) -> bool {
    missing_didactic(d).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bionet_core::ports::PortType;

    #[test]
    fn builtin_all_finished() {
        let c = Catalog::builtin();
        for comp in c.all() {
            assert!(is_finished(&comp.didactic), "{} unfinished: {:?}", comp.id, missing_didactic(&comp.didactic));
        }
    }

    #[test]
    fn missing_lists_fields() {
        assert_eq!(
            missing_didactic(&Didactic::default()),
            vec!["one_sentence", "paragraph", "derivation", "grounding", "references", "status"]
        );
    }

    #[test]
    fn ports_lookup() {
        let c = Catalog::builtin();
        let names: Vec<&str> = c.ports("bionet.lif", PortDir::In).iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, vec!["i_syn"]);
        assert_eq!(c.port("bionet.exp_cond", "i_syn").unwrap().ty, PortType::Current);
        let names: Vec<&str> = c.ports("bionet.exp_cond", PortDir::In).iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, vec!["pre", "v_post"]);
    }

    #[test]
    fn kinds() {
        let c = Catalog::builtin();
        let pk: Vec<&str> = c.population_kinds().map(|x| x.id.as_str()).collect();
        assert_eq!(pk, vec!["bionet.lif", "bionet.poisson"]);
        let sy: Vec<&str> = c.synapses().map(|x| x.id.as_str()).collect();
        assert_eq!(sy, vec!["bionet.exp_cond"]);
    }

    #[test]
    fn probe_state() {
        let c = Catalog::builtin();
        assert_eq!(c.first_probe_state("bionet.lif"), Some("v"));
        assert_eq!(c.first_probe_state("bionet.poisson"), None);
    }

    #[test]
    fn builtin_canonical() {
        use bionet_core::ir::Solver;
        let c = Catalog::builtin();
        let lif = c.get("bionet.lif").unwrap();
        let names: Vec<&str> = lif.params.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, vec!["tau_m", "c_m", "v_rest", "v_reset", "v_th", "t_ref", "i_e"]);
        let defs: Vec<f64> = lif.params.iter().map(|p| p.default).collect();
        assert_eq!(defs, vec![20.0, 250.0, -65.0, -70.0, -50.0, 2.0, 0.0]);
        let p = &c.get("bionet.poisson").unwrap().params[0];
        assert_eq!((p.name.as_str(), p.default, p.unit_label.as_str()), ("rate", 0.01, "1/ms"));
        let e = c.get("bionet.exp_cond").unwrap();
        let names: Vec<&str> = e.params.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, vec!["tau_syn", "e_rev"]);
        let defs: Vec<f64> = e.params.iter().map(|p| p.default).collect();
        assert_eq!(defs, vec![5.0, 0.0]);
        for comp in c.all() {
            assert_eq!(comp.solver, Solver::ExactLinear);
            assert!(comp.params.iter().all(|p| p.live), "{}", comp.id);
        }
    }
}
