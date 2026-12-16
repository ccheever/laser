use exact_plan::Plan;

/// Generate the data module declarations.
pub fn typescript(p: &Plan) -> Result<String, String> {
    crate::rust::emit(p, 17, &[], None)
}
/// Apply the exported tokens and Rust delegation list.
pub fn typescript_exporting(
    p: &Plan,
    exports: Option<&[String]>,
    rust_sources: &[String],
) -> Result<String, String> {
    crate::rust::emit(p, 20, rust_sources, exports)
}
/// Read the design's optional export list.
pub fn design_exports(contract: &std::path::Path) -> Option<Vec<String>> {
    design(Some(contract), None, None)
}
pub(crate) fn design_exports_from(text: &str) -> Option<Vec<String>> {
    design(None, Some(text), None)
}
pub(crate) fn design(
    contract: Option<&std::path::Path>,
    input: Option<&str>,
    overlay: Option<&str>,
) -> Option<Vec<String>> {
    let mut calls = crate::rust::Calls::new(if input.is_some() { 2 } else { 1 });
    let mut path = None;
    let mut bytes = None;
    let mut lines = None;
    let mut answer = None;
    loop {
        let req = calls.next();
        let ok = match req[3] {
            26 => {
                path = crate::design_path(contract.unwrap());
                path.is_some()
            }
            27 => {
                let entries: &[u32] = if overlay.is_some() { &[0, 0, 0] } else { &[] };
                let id = cli_k::cli_emit_overlay(27, 0, 0, entries).unwrap();
                bytes = if id == i64::from(u32::MAX) {
                    std::fs::read(path.take().unwrap()).ok()
                } else {
                    Some(
                        [overlay.unwrap()][usize::try_from(id).unwrap()]
                            .as_bytes()
                            .to_vec(),
                    )
                };
                bytes.is_some()
            }
            28 => {
                let s = input.map(str::as_bytes).or(bytes.as_deref()).unwrap();
                if cli_k::cli_emit_utf8(s).unwrap() {
                    lines = exact_forma::parse(std::str::from_utf8(s).unwrap())
                        .ok()
                        .and_then(|d| d.exports);
                }
                lines.is_some()
            }
            29 => {
                let source = lines.take().unwrap();
                let mut pool = Vec::new();
                let mut ends = vec![0u32];
                for line in source {
                    pool.extend_from_slice(line.value.as_bytes());
                    ends.push(pool.len().try_into().unwrap());
                }
                let mut ids = vec![0; ends.len() - 1];
                let n = cli_k::cli_emit_exports(&pool, &ends, &mut ids).unwrap();
                assert_eq!(usize::try_from(n).unwrap(), ids.len());
                answer = Some(
                    ids.into_iter()
                        .map(|id| {
                            let i = id as usize;
                            String::from_utf8(pool[ends[i] as usize..ends[i + 1] as usize].to_vec())
                                .unwrap()
                        })
                        .collect(),
                );
                true
            }
            0 => return answer,
            10 => return None,
            _ => unreachable!(),
        };
        calls.complete(req, ok, 0);
    }
}
pub(crate) fn parameter(name: &str) -> Option<String> {
    cli_k::cli_emit_parameter(name.as_bytes())
        .unwrap()
        .then(|| name.into())
}
// Supply one requested owner row, keeping opaque IDs and original
// spellings alive. The K table decides how to interpret the row.
pub(crate) trait Table {
    type Id: Clone;
    fn lend(&self, ty: &Self::Id, loan: &mut Loan<Self::Id>);
}

pub(crate) struct Noted<Id> {
    pub(crate) order: Vec<Id>,
    names: Vec<String>,
}
impl<Id> Default for Noted<Id> {
    fn default() -> Self {
        Self {
            order: Vec::new(),
            names: Vec::new(),
        }
    }
}
pub(crate) fn inline<T: Table>(types: &T, ty: &T::Id, shapes: &mut Noted<T::Id>) -> Option<String> {
    write_node(types, ty, shapes, false)
}
pub(crate) fn record<T: Table>(types: &T, ty: &T::Id, shapes: &mut Noted<T::Id>) -> Option<String> {
    write_node(types, ty, shapes, true)
}
fn string(t: &mut Vec<u32>, bytes: &mut Vec<u8>, s: &str) -> u32 {
    let id = (t.len() / 2).try_into().unwrap();
    t.extend([
        u32::try_from(bytes.len()).unwrap(),
        u32::try_from(s.len()).unwrap(),
    ]);
    bytes.extend(s.as_bytes());
    id
}

pub(crate) struct Loan<Id> {
    ids: Vec<Id>,
    words: Vec<String>,
    answers: Vec<u32>,
}

impl<Id> Loan<Id> {
    fn word(&mut self, value: &str) -> u32 {
        let index = self.words.len().try_into().unwrap();
        self.words.push(value.to_owned());
        index
    }
    pub(crate) fn row(&mut self, tag: u32, name: Option<&str>, alias: Option<&str>, count: usize) {
        let name = name.map_or(u32::MAX, |s| self.word(s));
        let alias = alias.map_or(u32::MAX, |s| self.word(s));
        self.answers
            .extend([tag, name, alias, count.try_into().unwrap()]);
    }
    pub(crate) fn atom(&mut self, tag: u32) {
        self.row(tag, None, None, 0);
    }
    pub(crate) fn child(&mut self, ty: Id) {
        self.ids.push(ty);
    }
    pub(crate) fn label(&mut self, value: &str) {
        let id = self.word(value);
        self.answers.push(id);
    }
    fn dictionary(&self, prior: usize) -> Vec<u8> {
        let mut table: [Vec<u32>; 12] = Default::default();
        let mut bytes = Vec::new();
        for value in &self.words {
            string(&mut table[0], &mut bytes, value);
        }
        table[10].extend(0..u32::try_from(prior).unwrap());
        crate::rust::view::pack(&table, &bytes, false)
    }
}

fn write_node<T: Table>(
    types: &T,
    ty: &T::Id,
    shapes: &mut Noted<T::Id>,
    body: bool,
) -> Option<String> {
    let mut loan = Loan {
        ids: vec![ty.clone()],
        words: shapes.names.clone(),
        answers: Vec::new(),
    };
    let mut dst = vec![0; 128];
    loop {
        let dictionary = loan.dictionary(shapes.names.len());
        let mut found = vec![0; 1 + 2 * loan.ids.len()];
        let n =
            cli_k::cli_emit_editor(&dictionary, &loan.answers, body, &mut found, &mut dst).unwrap();
        match n {
            -1 => {
                let next = dst.len().saturating_mul(2).min(u32::MAX as usize);
                assert!(next > dst.len(), "answer exceeds K slice width");
                dst.resize(next, 0);
            }
            -3..=-2 => panic!("invalid owner response {n}"),
            -4 | 0.. => {
                for pair in found[1..1 + 2 * found[0] as usize].chunks_exact(2) {
                    shapes.order.push(loan.ids[pair[0] as usize].clone());
                    shapes.names.push(loan.words[pair[1] as usize].clone());
                }
                if n == -4 {
                    return None;
                }
                dst.truncate(n as usize);
                return Some(String::from_utf8(dst).unwrap());
            }
            _ => {
                let i = u32::try_from(-5 - n).unwrap();
                loan.answers.push(i);
                types.lend(&loan.ids[i as usize].clone(), &mut loan);
            }
        }
    }
}
