use super::{k, written};

#[derive(Default)]
pub(crate) struct Union(u32);
impl Union {
    pub(crate) fn is_empty(&self) -> bool {
        self.0 == 0
    }
}

// The caller supplies storage for the K-owned report. The first two
// fields are borrowed separately by the build entry's terminal writer.
pub(crate) struct Needs {
    pub(crate) early_input: Option<admission::Decision>,
    pub(crate) early_input_source: Option<exact_diag::Range>,
    pub(crate) union: Union,
    data: Vec<u32>,
    text: Vec<u8>,
}
impl Default for Needs {
    fn default() -> Self {
        Self {
            early_input: None,
            early_input_source: None,
            union: Union::default(),
            data: vec![0; 6],
            text: Vec::new(),
        }
    }
}
impl Needs {
    pub(crate) fn readonly_sites(&self) -> impl Iterator<Item = usize> + '_ {
        self.data[6..].chunks_exact(5).filter_map(|row| {
            k::web_control_readonly(row[1])
                .unwrap()
                .then_some(row[0] as usize)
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
    use exact_diag::{Class, Severity};
    let level = k::web_control_level().unwrap() as usize;
    let id = exact_diag::Id {
        name: static_str(field(0)),
        title: static_str(field(1)),
        class: [
            Class::Finding,
            Class::Usage,
            Class::Environment,
            Class::Internal,
        ][level & 255],
        severity: [Severity::Error, Severity::Warning][level >> 8],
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
    let code = admission::report_code(&verdict.decision);
    let mut data = vec![0; 6 + 5 * rows.len()];
    let used = k::web_control_index(result as u32, code, &masks, &mut data).unwrap();
    assert!(used >= 6);
    data.truncate(used as usize);
    let early_input = (data[0] != 0).then_some(verdict.decision);
    let early_input_source = verdict.location(plan, map, app);
    let mut text = Vec::new();
    let mut fields = vec![0; 5];
    let word = |n: usize| u32::try_from(n).unwrap();
    if let Some(r) = &early_input_source {
        fields.copy_from_slice(&[
            word(r.file.len() + 1),
            word(r.start),
            word(r.end),
            word(r.line),
            word(r.column),
        ]);
        text.extend_from_slice(r.file.as_bytes());
    }
    for row in data[6..].chunks_exact(5) {
        let site = row[0] as usize;
        let node = plan.node(exact_plan::NodesId(row[0]));
        let tag = crate::projection::nodes::plan_element(plan, &node)
            .ok()
            .map(|(t, _)| t);
        let test_id = props::literal(plan, site, PropId::TestId);
        let source = crate::provenance::range(map, site, app)
            .ok()
            .map(|r| written(|d| k::web_control_location(r.file.as_bytes(), word(r.line), d)));
        for field in [tag, test_id, source] {
            fields.push(field.as_ref().map_or(0, |s| word(s.len() + 1)));
            if let Some(s) = field {
                text.extend_from_slice(s.as_bytes());
            }
        }
    }
    let union = k::web_control_complete(&mut data, &fields)
        .unwrap()
        .try_into()
        .unwrap();
    Needs {
        early_input,
        early_input_source,
        union: Union(union),
        data,
        text,
    }
}
fn kind_code(node: u8, name: &str) -> u32 {
    k::web_control_kind(node, name.as_bytes())
        .unwrap()
        .try_into()
        .unwrap()
}

impl serde::Serialize for Needs {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let json = written(|d| k::web_control_json(&self.data, &self.text, d));
        host_value(json.as_bytes())
            .ok_or_else(|| serde::ser::Error::custom("bad report"))?
            .serialize(serializer)
    }
}
