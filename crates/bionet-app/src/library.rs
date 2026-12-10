//! Component catalog compiled from the embedded `.bn` library files.
use crate::catalog::Catalog;
use bionet_core::ir::ComponentIr;

#[derive(Clone, Debug, PartialEq)]
pub struct ComponentLoadError {
    pub file: String,
    pub message: String,
}

/// Compile every source with bionet_dsl::compile. Errors -> ComponentLoadError{file, message: first
/// diagnostic's Display}; warnings are ignored (the component loads). Duplicate ids: the later file is an
/// error "duplicate component id {id}". If zero components compile, returns Catalog::builtin().
pub fn catalog_from_sources(sources: &[(String, String)]) -> (Catalog, Vec<ComponentLoadError>) {
    let mut comps: Vec<bionet_core::ir::ComponentIr> = Vec::new();
    let mut errs = Vec::new();
    for (file, src) in sources {
        match compile_one(src) {
            Ok(ir) => {
                if comps.iter().any(|x| x.id == ir.id) {
                    errs.push(ComponentLoadError { file: file.clone(), message: format!("duplicate component id {}", ir.id) });
                } else {
                    comps.push(ir);
                }
            }
            Err((_, message)) => errs.push(ComponentLoadError { file: file.clone(), message }),
        }
    }
    if comps.is_empty() {
        return (Catalog::builtin(), errs);
    }
    (Catalog::new(comps), errs)
}

/// Compile one `.bn` source. Err = (line of the first error, its Display text "line:col: error[..]: ..").
pub fn compile_one(src: &str) -> Result<ComponentIr, (u32, String)> {
    match bionet_dsl::compile(src) {
        Ok(c) => Ok(c.ir),
        Err(diags) => {
            let first = diags.iter().find(|d| d.severity == bionet_dsl::Severity::Error).or_else(|| diags.first());
            Err(first.map(|d| (d.span.line, d.to_string())).unwrap_or_else(|| (1, "unknown error".to_string())))
        }
    }
}

/// One user component for [`merge_components`].
#[derive(Clone, Debug)]
pub struct UserComponent {
    /// Shown in errors (the full path of the `.bn` file).
    pub file: String,
    pub ir: ComponentIr,
    /// A developer's edit of a repository `components/` file: it replaces the built-in with the same id.
    pub replaces_builtin: bool,
}

/// Built-ins first (in order, overridden in place), then user components. A user id that is already taken
/// (by a built-in, unless `replaces_builtin`, or by an earlier user file) is an error "duplicate component id {id}".
pub fn merge_components(base: &[ComponentIr], user: &[UserComponent]) -> (Vec<ComponentIr>, Vec<ComponentLoadError>) {
    let mut out: Vec<ComponentIr> = base.to_vec();
    let mut errs = Vec::new();
    let mut taken: Vec<String> = Vec::new();
    for u in user {
        let id = &u.ir.id;
        let in_base = base.iter().position(|c| &c.id == id);
        if taken.contains(id) || (in_base.is_some() && !u.replaces_builtin) {
            errs.push(ComponentLoadError { file: u.file.clone(), message: format!("duplicate component id {id}") });
            continue;
        }
        taken.push(id.clone());
        match in_base {
            Some(k) => out[k] = u.ir.clone(),
            None => out.push(u.ir.clone()),
        }
    }
    (out, errs)
}

/// (file name, source) of the embedded built-in component with this id.
pub fn builtin_source(id: &str) -> Option<(String, String)> {
    let needle = format!("id \"{id}\"");
    crate::embedded::component_sources().into_iter().find(|(_, src)| src.contains(&needle))
}

/// An editable copy of a built-in source: id `user.<name>` and component name `my_<name>` (shown as "My <name>"),
/// where `<name>` is the id without its `bionet.` prefix. Returns (name, new id, new source), or None when the
/// source does not contain `id "<id>"`.
pub fn user_copy(src: &str, id: &str) -> Option<(String, String, String)> {
    let name: String = id
        .strip_prefix("bionet.")
        .unwrap_or(id)
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
        .collect();
    let new_id = format!("user.{name}");
    let needle = format!("id \"{id}\"");
    let at = src.find(&needle)?;
    let mut out = format!("{}id \"{new_id}\"{}", &src[..at], &src[at + needle.len()..]);
    // rename the component itself so the Components list tells the copy from the original
    if let Some(k) = out.find("component ") {
        let rest = &out[k + "component ".len()..];
        let len = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(rest.len());
        let old = rest[..len].to_string();
        if !old.is_empty() && !old.starts_with("my_") {
            out.replace_range(k + "component ".len()..k + "component ".len() + len, &format!("my_{old}"));
        }
    }
    let header = format!("// Your editable copy of {id}. Save the file and BioNet reloads it; press Build to use the change.\n");
    Some((name, new_id, header + &out))
}

pub fn load_catalog() -> (Catalog, Vec<ComponentLoadError>) {
    catalog_from_sources(&crate::embedded::component_sources())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(c: &Catalog) -> Vec<String> {
        c.all().iter().map(|x| x.id.clone()).collect()
    }

    #[test]
    fn embedded_all_compile() {
        let (c, errs) = load_catalog();
        assert!(errs.is_empty(), "{errs:?}");
        for id in ["bionet.exp_cond", "bionet.exp_cond_stdp", "bionet.lif", "bionet.poisson", "bionet.surrogate_lif"] {
            assert!(ids(&c).contains(&id.to_string()), "{id}");
        }
        let b = Catalog::builtin();
        for id in ["bionet.lif", "bionet.poisson", "bionet.exp_cond"] {
            let (x, y) = (c.get(id).unwrap(), b.get(id).unwrap());
            assert_eq!(x.params.len(), y.params.len(), "{id}");
            for (p, q) in x.params.iter().zip(&y.params) {
                assert_eq!((&p.name, p.default, p.min, p.max, p.live), (&q.name, q.default, q.min, q.max, q.live), "{id}.{}", p.name);
            }
        }
    }

    #[test]
    fn bad_component_reported() {
        let lif = crate::embedded::component_sources().into_iter().find(|(n, _)| n == "lif.bn").unwrap().1;
        let (c, errs) = catalog_from_sources(&[("bad.bn".into(), "component x {".into()), ("lif.bn".into(), lif)]);
        assert_eq!(ids(&c), vec!["bionet.lif"]);
        assert_eq!(errs.len(), 1);
        assert_eq!(errs[0].file, "bad.bn");
    }

    #[test]
    fn fallback_when_empty() {
        let (c, errs) = catalog_from_sources(&[("bad.bn".into(), "nope".into())]);
        assert_eq!(ids(&c), ids(&Catalog::builtin()));
        assert_eq!(errs.len(), 1);
    }

    #[test]
    fn user_and_builtin_merge_and_duplicates() {
        let (c, _) = load_catalog();
        let base = c.all().to_vec();
        let (_, src) = builtin_source("bionet.lif").unwrap();
        let (name, id, copy) = user_copy(&src, "bionet.lif").unwrap();
        assert_eq!((name.as_str(), id.as_str()), ("lif", "user.lif"));
        let ir = compile_one(&copy).unwrap();
        assert_eq!(ir.id, "user.lif");
        assert_eq!(crate::palette::display_name(&ir.name), "My lif");
        let u = |file: &str, ir: &ComponentIr, rep| UserComponent { file: file.into(), ir: ir.clone(), replaces_builtin: rep };
        let (all, errs) = merge_components(&base, &[u("a.bn", &ir, false)]);
        assert!(errs.is_empty());
        assert_eq!(all.len(), base.len() + 1);
        assert_eq!(all.last().unwrap().id, "user.lif");
        // the same id twice, and a built-in id from a user file: errors, first one wins
        let builtin = compile_one(&src).unwrap();
        let (all, errs) = merge_components(&base, &[u("a.bn", &ir, false), u("b.bn", &ir, false), u("c.bn", &builtin, false)]);
        assert_eq!(all.len(), base.len() + 1);
        assert_eq!(errs.iter().map(|e| (e.file.as_str(), e.message.as_str())).collect::<Vec<_>>(),
            vec![("b.bn", "duplicate component id user.lif"), ("c.bn", "duplicate component id bionet.lif")]);
        // a developer's repository edit replaces the built-in in place
        let mut edited = builtin.clone();
        edited.didactic.one_sentence = "edited".into();
        let (all, errs) = merge_components(&base, &[u("lif.bn", &edited, true)]);
        assert!(errs.is_empty() && all.len() == base.len());
        assert_eq!(all.iter().find(|c| c.id == "bionet.lif").unwrap().didactic.one_sentence, "edited");
    }

    #[test]
    fn compile_error_has_a_line() {
        let (line, msg) = compile_one("component x : neuron {\n  id \"user.x\";\n  param a : ms = ;\n}").unwrap_err();
        assert!(line >= 1 && msg.starts_with(&format!("{line}:")), "{line} {msg}");
    }
}
