use super::{k, written};
const NAMES: [&str; 9] = [
    "cancel",
    "composition",
    "early",
    "hold",
    "offer",
    "readonly",
    "settle",
    "unread",
    "writer",
];
fn labels(mask: u32) -> Vec<&'static str> {
    NAMES
        .into_iter()
        .enumerate()
        .filter_map(|(i, s)| (mask & (1 << i) != 0).then_some(s))
        .collect()
}
impl Needs {
    pub(crate) fn readonly_sites(&self) -> impl Iterator<Item = usize> + '_ {
        self.controls.iter().filter_map(|(site, labels)| {
            let mask = NAMES
                .iter()
                .enumerate()
                .fold(0, |m, (i, s)| m | ((labels.contains(s) as u32) << i));
            k::web_control_readonly(mask).unwrap().then_some(*site)
        })
    }
}
pub(crate) fn readonly_diagnostic(
    site: usize,
    map: &contract::SourceMap,
    app: &Path,
) -> exact_diag::Diagnostic {
    let field = |i| written(|d| k::web_control_diagnostic(i, d));
    let static_str = |s: String| {
        ["web.control-readonly", "An unread text field is readonly"]
            .into_iter()
            .find(|&v| s == v)
            .unwrap()
    };
    let id = exact_diag::Id {
        name: static_str(field(0)),
        title: static_str(field(1)),
        class: exact_diag::Class::Finding,
        severity: exact_diag::Severity::Warning,
    };
    let mut finding = exact_diag::Diagnostic::new(id, field(2));
    finding.range = crate::provenance::range(map, site, app).ok();
    finding
}
pub(super) fn editable(plan: &Plan, site: usize) -> bool {
    let lowered = props::binding(plan, site, PropId::Editable)
        .map(|binding| crate::expr::lower(plan, binding.expr, &Default::default()));
    let (status, s) = match lowered.as_ref() {
        None => (0, ""),
        Some(Ok(s)) => (1, s.as_str()),
        Some(Err(_)) => (2, ""),
    };
    k::web_control_editable(status, s.as_bytes()).unwrap() == 1
}
pub(crate) fn needs(plan: &Plan, map: &contract::SourceMap, app: &Path) -> Needs {
    let (doc, rows) = inputs(plan);
    let verdict = admission::for_plan(plan);
    let mut masks = vec![0; rows.len()];
    let result = k::web_control_needs(doc, &rows, &mut masks).unwrap();
    assert!(result >= 0);
    let mut answer = Needs {
        early_input: (result & 512 != 0).then_some(verdict.decision),
        early_input_source: verdict.location(plan, map, app),
        union: labels(result as u32).into_iter().collect(),
        ..Needs::default()
    };
    for (site, mask) in masks.into_iter().enumerate().filter(|(_, m)| *m != 0) {
        let node = plan.node(exact_plan::NodesId(site as u32));
        let parts = labels(mask);
        let source = crate::provenance::range(map, site, app).ok().map(|r| {
            written(|d| k::web_control_location(r.file.as_bytes(), r.line.try_into().unwrap(), d))
        });
        answer.control_sources.push(ControlSource {
            site,
            parts: parts.clone(),
            source,
            tag: crate::projection::nodes::plan_element(plan, &node)
                .ok()
                .map(|(t, _)| t),
            test_id: props::literal(plan, site, PropId::TestId),
        });
        answer.controls.push((site, parts));
    }
    answer
}
fn kind_code(node: u8, name: &str) -> u32 {
    k::web_control_kind(node, name.as_bytes())
        .unwrap()
        .try_into()
        .unwrap()
}

// Build entry requests a serde_json::Value. Transport the complete K document
// into that host type, without giving the Rust Needs type a derived serializer.
impl serde::Serialize for Needs {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut rows = vec![
            self.early_input.as_ref().map_or(0, admission::report_code),
            0,
            0,
            0,
            0,
            0,
        ];
        let mut text = Vec::new();
        let word = |n: usize| u32::try_from(n).unwrap();
        if let Some(r) = &self.early_input_source {
            rows[1..].copy_from_slice(&[
                word(r.file.len() + 1),
                word(r.start),
                word(r.end),
                word(r.line),
                word(r.column),
            ]);
            text.extend_from_slice(r.file.as_bytes());
        }
        for source in &self.control_sources {
            let mask = source.parts.iter().fold(0, |bits, p| {
                bits | (1 << NAMES.iter().position(|n| n == p).unwrap())
            });
            rows.extend([word(source.site), mask]);
            for field in [&source.tag, &source.test_id, &source.source] {
                rows.push(field.as_ref().map_or(0, |s| word(s.len() + 1)));
                if let Some(value) = field {
                    text.extend_from_slice(value.as_bytes());
                }
            }
        }
        let result = written(|d| k::web_control_json(&rows, &text, d));
        let value: serde_json::Value =
            serde_json::from_str(&result).map_err(serde::ser::Error::custom)?;
        value.serialize(serializer)
    }
}
