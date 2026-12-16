//! Generated K bindings live in the separate term_abi crate.
#![allow(missing_docs)]
use crate::{LowerError, Sites};
use contract_syntax::Span;
use contract_types::Checked;
use exact_plan::{
    ActionsId, DerivesId, HandlersId, MutationsId, NodesId, Plan, RegionsId, ResourcesId,
    SequencesId, SlotsId, StrId, TimersId,
};
use std::sync::LazyLock;
use term_abi as k;
mod projection;
#[cfg(test)]
mod tests;
#[cfg(test)]
use tests::Seed;

// PUBLIC_DATA

#[derive(Clone, PartialEq, Eq)]
pub struct Inputs(Vec<Input>);
impl Inputs {
    pub fn values(&self) -> Vec<Input> {
        self.0.clone()
    }
}
impl std::fmt::Debug for Inputs {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

fn decode_input(x: u64) -> Input {
    use Input::*;
    let i = x as u32;
    let opt = (i != u32::MAX).then_some(i);
    match x >> 48 {
        0 => Reply(ResourcesId(i)),
        1 => Mutation(MutationsId(i)),
        2 => Slot(SlotsId(i)),
        3 => Snapshot(SlotsId(i)),
        4 => PersistedState(SlotsId(i)),
        5 => CarriedState(SlotsId(i)),
        6 => LateState(SlotsId(i)),
        7 => Locale(SlotsId(i)),
        8 => Parameter(ActionsId(i), (x >> 32) as u16),
        9 => Route,
        10 => RouteStack,
        11 => RouteParameter(opt.map(StrId)),
        12 => Query(opt.map(StrId)),
        13 => Clock,
        14 => Geometry,
        15 => SharedFiles,
        16 => Row(opt.map(RegionsId)),
        17 => AnalysisSnapshotLimit,
        18 => AnalysisCallbackLimit,
        19 => AnalysisIncomplete,
        20 => PlanValue,
        _ => unreachable!(),
    }
}
fn decode_bound(m: &[u64], q: usize) -> Bound {
    let root = m[q + 6] as usize;
    if root == 0 {
        return Bound::AtMost(m[q + 5]);
    }
    if m[root] == 0 {
        return Bound::FromInput(decode_input(m[root + 2]));
    }
    let start = m[root + 4] as usize;
    Bound::FromInputs(Inputs(
        m[start..start + m[root + 5] as usize]
            .iter()
            .copied()
            .map(decode_input)
            .collect(),
    ))
}
fn site(m: &[u64], at: usize) -> Site {
    let word = |k: usize| u32::try_from(m[at + k]).unwrap();
    site_of(word(1), word(2), if m[at + 1] == 3 { word(3) } else { 0 })
}
fn site_of(tag: u32, i: u32, handler: u32) -> Site {
    use Site::*;
    match tag {
        0 => Action(ActionsId(i)),
        1 => Derive(DerivesId(i)),
        2 => State(SlotsId(i)),
        3 => Handler(NodesId(i), HandlersId(handler)),
        4 => Timer(TimersId(i)),
        5 => Sequence(SequencesId(i)),
        6 => Resource(ResourcesId(i)),
        7 => RenderRegion(RegionsId(i)),
        8 => RenderNode(NodesId(i)),
        _ => unreachable!(),
    }
}

impl SiteBound {
    pub fn holds_for_all_admitted_values(&self) -> bool {
        let (tag, n) = match self.steps {
            Bound::AtMost(n) => (0, n),
            Bound::FromInput(_) => (1, 0),
            Bound::FromInputs(_) => (2, 0),
        };
        k::cl_termination_site_bound_holds_for_all_admitted_values(tag, n).unwrap()
    }
}
fn traced_pass() {
    static TRACE: std::sync::Once = std::sync::Once::new();
    TRACE.call_once(|| {
        if let Some(path) = std::env::var_os("TERM_TRACE") {
            std::fs::write(path, "termination").unwrap();
        }
    });
}
fn doubled(n: usize) -> usize {
    let next = n.checked_mul(2).expect("termination capacity overflow");
    projection::width(next);
    next
}
struct Visits {
    total: usize,
    m: Vec<u64>,
    p: Vec<u32>,
    text: Vec<u8>,
}
struct Pass<'a> {
    plan: &'a Plan,
    #[cfg(test)]
    seed: Seed,
}
impl<'a> Pass<'a> {
    fn new(plan: &'a Plan) -> Self {
        Self {
            plan,
            #[cfg(test)]
            seed: Seed::None,
        }
    }
    fn run(self) -> (Vec<SiteBound>, Visits) {
        self.analyze(0)
    }
    fn analyze(self, mode: u32) -> (Vec<SiteBound>, Visits) {
        let (p, text) = projection::project(self.plan);
        let mut m = vec![0; 2048];
        #[cfg(test)]
        let seed = self.seed as u32;
        #[cfg(not(test))]
        let seed = 0;
        loop {
            let code = &self.plan.code;
            let result = match (mode, seed) {
                (0, 0) => k::cl_termination_bounds(&mut m, &p, &text, code),
                (1, 0) => k::cl_termination_check_new(&mut m, &p, &text, code),
                (2, 0) => {
                    k::cl_termination_check_with_render_bindings(&mut m, &p, &text, code, false)
                }
                _ => k::cl_termination_check(&mut m, &p, &text, code, mode, seed),
            };
            match result.unwrap() {
                0 => break,
                2 => m.resize(doubled(m.len()), 0),
                s => panic!("rejected plan projection {s}"),
            }
        }
        traced_pass();
        let mut bounds = Vec::with_capacity(m[33] as usize);
        let mut at = k::cl_termination_check_bounds(&m).unwrap() as usize;
        while at != 0 {
            let q = m[at + 4] as usize;
            let r = m[at + 5] as usize;
            bounds.push(SiteBound {
                site: site(&m, at),
                steps: decode_bound(&m, q),
                instances: decode_bound(&m, r),
                assumptions: Assumptions::AdmittedValues,
                remedies: u8::try_from(m[q + 7]).unwrap(),
                row_remedies: u8::try_from(m[r + 7]).unwrap(),
            });
            at = m[at] as usize;
        }
        m.truncate(m[20] as usize);
        (
            bounds,
            Visits {
                total: m[22] as usize,
                m,
                p,
                text,
            },
        )
    }
}
pub fn termination_bounds(plan: &Plan) -> Vec<SiteBound> {
    Pass::new(plan).run().0
}

static LABELS: LazyLock<[String; 14]> = LazyLock::new(|| {
    std::array::from_fn(|i| {
        let mut b = [0; 128];
        let n = k::cl_termination_coverage_rows(projection::width(i), &mut b).unwrap();
        String::from_utf8(b[..n as usize].to_vec()).unwrap()
    })
});
#[derive(Clone, Copy, Debug, Default)]
pub struct Coverage([(usize, usize); 14]);
impl Coverage {
    pub fn rows(&self) -> impl Iterator<Item = (&'static str, usize, usize)> {
        self.0
            .into_iter()
            .enumerate()
            .map(|(i, (v, e))| (LABELS[i].split_once('|').unwrap().0, v, e))
    }
}
#[cfg(test)]
mod coverage {
    static TABLES: std::sync::LazyLock<Vec<(&'static str, Vec<&'static str>)>> =
        std::sync::LazyLock::new(|| {
            super::LABELS
                .iter()
                .map(|s| {
                    let mut cols = s.split_once('|').unwrap().1.split_whitespace();
                    (cols.next().unwrap(), cols.collect())
                })
                .collect()
        });
    static CODE_COLUMNS: std::sync::LazyLock<Vec<(&'static str, &'static [&'static str])>> =
        std::sync::LazyLock::new(|| {
            TABLES
                .iter()
                .map(|(name, fields)| (*name, fields.as_slice()))
                .collect()
        });
    #[path = "../coverage_tests.rs"]
    mod tests;
}

pub struct Check<'a> {
    plan: &'a Plan,
    bounds: Vec<SiteBound>,
    visits: Visits,
}
impl<'a> Check<'a> {
    pub fn new(plan: &'a Plan) -> Self {
        Self::with_render_bindings(plan, true)
    }
    pub fn with_render_bindings(plan: &'a Plan, render: bool) -> Self {
        let (bounds, visits) = Pass::new(plan).analyze(if render { 1 } else { 2 });
        Self {
            plan,
            bounds,
            visits,
        }
    }
    pub fn coverage(&self) -> Coverage {
        let m = &self.visits.m;
        let c = k::cl_termination_check_coverage(m).unwrap();
        Coverage(std::array::from_fn(|i| {
            (
                m[c.visited as usize + i] as usize,
                m[c.expected as usize + i] as usize,
            )
        }))
    }
    pub fn iteration_sites(&self) -> usize {
        k::cl_termination_check_iteration_sites(&self.visits.m).unwrap() as usize
    }
    pub fn bounds(&self) -> &[SiteBound] {
        &self.bounds
    }
    pub fn has_warnings(&self) -> bool {
        k::cl_termination_check_has_warnings(&self.visits.m).unwrap()
    }
    pub fn warnings(mut self, mapped: &Sites, emit: impl FnMut(Site, LowerError)) {
        warnings::format_for(
            self.plan,
            (None, Some(mapped)),
            self.bounds,
            true,
            emit,
            &mut self.visits,
            #[cfg(test)]
            Seed::None,
        );
    }
}

// The K span tables, then the original spans by handle (0 is root) with
// six words per handle for shared/term_emit: handle, source, line,
// column, end column and expression (not public on Span, so 0).
fn spans(checked: Option<&Checked>, mapped: Option<&Sites>) -> (Vec<u32>, Vec<u32>, Vec<Span>) {
    let mut tables: [Vec<Span>; 18] = Default::default();
    if let Some(s) = mapped {
        tables[0] = s.actions.iter().map(|x| x.span).collect();
        tables[1] = s.derives.iter().map(|x| x.span).collect();
        tables[2] = s.slots.iter().map(|x| x.span).collect();
        tables[4] = s.timers.clone();
        tables[5] = s.sequences.clone();
        tables[6] = s.resources.iter().map(|x| x.span).collect();
        tables[7] = s.region_spans.iter().map(|x| x.0).collect();
        tables[8] = s.nodes.iter().map(|x| x.span).collect();
    }
    let mut root = Span::default();
    if let Some(c) = checked {
        let r = &c.expanded.root;
        tables[9] = r.actions.iter().map(|x| x.span).collect();
        tables[10] = r.derives.iter().map(|x| x.span).collect();
        tables[11] = r.states.iter().map(|x| x.span).collect();
        tables[13] = r.tasks.iter().map(|x| x.span).collect();
        tables[14] = r.sequences.iter().map(|x| x.span).collect();
        tables[15] = r.resources.iter().map(|x| x.span).collect();
        root = r.span;
    }
    let mut original = vec![root];
    original.extend(tables.iter().flatten().copied());
    let rows = original
        .iter()
        .enumerate()
        .flat_map(|(i, s)| [projection::width(i), s.source_id, s.line, s.col, s.end_col, 0])
        .collect();
    (
        projection::span_tables(tables, mapped.is_some(), root),
        rows,
        original,
    )
}
static IDS: LazyLock<[String; 2]> = LazyLock::new(|| {
    std::array::from_fn(|i| {
        let mut b = [0; 64];
        let n = k::cl_termination_warning_id(projection::width(i), &mut b).unwrap();
        String::from_utf8(b[..n as usize].to_vec()).unwrap()
    })
});
mod warnings {
    use super::*;
    pub(super) fn format_for(
        _plan: &Plan,
        inputs: (Option<&Checked>, Option<&Sites>),
        _bounds: Vec<SiteBound>,
        rows: bool,
        emit: impl FnMut(Site, LowerError),
        visits: &mut Visits,
        #[cfg(test)] seed: Seed,
    ) {
        #[cfg(not(test))]
        let seed = 0u32;
        let (spans, rows_k, original) = spans(inputs.0, inputs.1);
        let mut b = vec![0; 2048];
        let mut m = Vec::new();
        loop {
            m.clone_from(&visits.m);
            let required = visits.m.len().checked_add(b.len()).unwrap();
            projection::width(required);
            m.resize(required, 0);
            #[cfg(test)]
            {
                let mut s = m[31] as usize;
                for row in &_bounds {
                    if let Bound::FromInput(i) = row.steps {
                        assert_eq!(
                            k::cl_termination_replace_input(&mut m, projection::width(s), input(i))
                                .unwrap(),
                            0
                        );
                    }
                    s = m[s] as usize;
                }
            }
            match k::cl_termination_check_warnings(
                &mut m,
                &mut b,
                &visits.p,
                &visits.text,
                &spans,
                rows,
                seed as u32,
            )
            .unwrap()
            {
                0 => break,
                2 => b.resize(doubled(b.len()), 0),
                s => panic!("refused warning projection {s}"),
            }
        }
        visits.total = m[22] as usize;
        deliver(&m, &b, &rows_k, &original, emit);
    }
    // K's shared cl_emit_warnings reads the list; the host only converts
    // its flattened findings into Site and LowerError values.
    pub(super) fn deliver(
        m: &[u64],
        b: &[u8],
        rows: &[u32],
        original: &[Span],
        mut emit: impl FnMut(Site, LowerError),
    ) {
        let (mut sites, mut words, mut text) = (vec![0; 1 + 4 * 16], vec![0; 9 * 16], vec![0; 2048]);
        loop {
            match k::cl_termination_emit(m, b, rows, &mut sites, &mut words, &mut text).unwrap() {
                0 => break,
                2 => {
                    sites.resize(doubled(sites.len()), 0);
                    words.resize(doubled(words.len()), 0);
                    text.resize(doubled(text.len()), 0);
                }
                s => panic!("refused warning delivery {s}"),
            }
        }
        for i in 0..sites[0] as usize {
            let s = &sites[1 + 4 * i..5 + 4 * i];
            let w = &words[9 * i..9 * i + 9];
            let bytes = |a: u32, z: u32| String::from_utf8(text[a as usize..z as usize].to_vec()).unwrap();
            let id = bytes(w[0], w[1]);
            emit(
                site_of(s[0], s[1], s[2]),
                LowerError {
                    id: IDS.iter().find(|x| **x == id).unwrap(),
                    message: bytes(w[2], w[3]),
                    span: original[s[3] as usize],
                },
            );
        }
    }
}
fn collect(
    plan: &Plan,
    checked: Option<&Checked>,
    mapped: Option<&Sites>,
    dst: &mut Vec<LowerError>,
) {
    let (p, text) = projection::project(plan);
    let (spans, rows, original) = spans(checked, mapped);
    let mut m = vec![0; 2048];
    let mut b = vec![0; 2048];
    loop {
        let result = match (checked, mapped) {
            (Some(_), _) => k::cl_termination_append_warnings(
                &mut m, &mut b, &p, &text, &plan.code, &spans, true,
            ),
            (None, Some(_)) => k::cl_termination_plan_warnings_mapped(
                &mut m, &mut b, &p, &text, &plan.code, &spans,
            ),
            (None, None) => k::cl_termination_plan_warnings(&mut m, &mut b, &p, &text, &plan.code),
        };
        match result.unwrap() {
            0 => break,
            2 => {
                m.resize(doubled(m.len()), 0);
                b.resize(doubled(b.len()), 0);
            }
            s => panic!("refused plan warning projection {s}"),
        }
    }
    traced_pass();
    warnings::deliver(&m, &b, &rows, &original, |_, e| dst.push(e));
}
pub fn plan_warnings(plan: &Plan) -> Vec<LowerError> {
    let mut v = vec![];
    collect(plan, None, None, &mut v);
    v
}
pub fn plan_warnings_mapped(plan: &Plan, mapped: &Sites) -> Vec<LowerError> {
    let mut v = vec![];
    collect(plan, None, Some(mapped), &mut v);
    v
}
pub(crate) fn append_warnings(
    result: &Result<(Plan, Option<Sites>), Vec<LowerError>>,
    checked: &Checked,
    warnings: &mut Vec<LowerError>,
) {
    if let Ok((plan, mapped)) = result {
        collect(plan, Some(checked), mapped.as_ref(), warnings)
    } else {
        assert_eq!(
            k::cl_termination_append_warnings(&mut [], &mut [], &[], &[], &[], &[], false).unwrap(),
            0
        );
    }
}
