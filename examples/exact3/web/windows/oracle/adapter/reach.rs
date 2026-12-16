extern crate windows_k as k;
use exact_plan::Plan;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum EdgeMargin {
    Uniform([(f64, bool); 2]),
    StartOnly(Option<[(f64, bool); 2]>),
}

pub(crate) fn pack(m: Option<EdgeMargin>) -> (u32, u64, u64) {
    use EdgeMargin::*;
    match m {
        None => (0, 0, 0),
        Some(StartOnly(None)) => (8, 0, 0),
        Some(Uniform([(x, a), (y, b)]) | StartOnly(Some([(x, a), (y, b)]))) => (
            1 + 2 * a as u32 + 4 * b as u32 + 8 * matches!(m, Some(StartOnly(_))) as u32,
            x.to_bits(),
            y.to_bits(),
        ),
    }
}

pub(crate) fn unpack(tag: u32, a: u64, b: u64) -> Option<EdgeMargin> {
    let pair = [
        (f64::from_bits(a), tag & 2 != 0),
        (f64::from_bits(b), tag & 4 != 0),
    ];
    match tag {
        0 => None,
        8 => Some(EdgeMargin::StartOnly(None)),
        9.. => Some(EdgeMargin::StartOnly(Some(pair))),
        _ => Some(EdgeMargin::Uniform(pair)),
    }
}
impl Default for EdgeMargin {
    fn default() -> Self {
        k::observed("margin_default");
        let v = k::web_margin_default().unwrap();
        unpack(v.tag, v.before, v.after).unwrap()
    }
}
impl EdgeMargin {
    pub(crate) fn parse(value: &str) -> Option<Self> {
        if value.len() > 65536 {
            let mut rows = [k::WebWindowsDecimal::default()];
            let mut digits = [0; 806];
            let mut chunks = value.as_bytes().chunks(65536).peekable();
            while let Some(chunk) = chunks.next() {
                let tag =
                    k::web_margin_part(chunk, chunks.peek().is_none(), &mut rows, &mut digits)
                        .unwrap();
                k::observed("margin_part");
                if tag != 16 {
                    return unpack(tag.try_into().unwrap(), rows[0].before, rows[0].after);
                }
            }
            unreachable!();
        }
        k::observed("margin_parse");
        let mut lengths = [0; 2];
        let tag = k::web_margin_parse(value.as_bytes(), &mut lengths).unwrap();
        unpack(tag.try_into().unwrap(), lengths[0], lengths[1])
    }
    pub(crate) fn start_only(m: Option<Self>) -> Self {
        k::observed("margin_start_only");
        let (tag, a, b) = pack(m);
        unpack(k::web_margin_start_only(tag).unwrap(), a, b).unwrap()
    }
    pub(crate) fn uniform(self) -> Option<Self> {
        k::observed("margin_uniform");
        let (tag, a, b) = pack(Some(self));
        unpack(k::web_margin_uniform(tag).unwrap(), a, b)
    }
    pub(crate) fn nonzero(self) -> bool {
        k::observed("margin_nonzero");
        let (tag, a, b) = pack(Some(self));
        k::web_margin_nonzero(tag, a, b).unwrap()
    }
}
pub(crate) fn enabled(plan: &Plan) -> bool {
    k::observed("reach_enabled");
    let bindings: Vec<_> = plan
        .bindings
        .iter()
        .map(|b| ((b.kind as u32) << 16) | b.id as u32)
        .collect();
    k::web_reach_enabled(&bindings).unwrap()
}
pub(crate) fn admit(plan: &Plan, site: usize) -> Result<(), String> {
    let node = plan.node(exact_plan::NodesId(site as u32));
    let bindings: Vec<_> = node
        .bindings
        .iter()
        .map(|id| plan.binding(id))
        .map(|b| ((b.kind as u32) << 16) | b.id as u32)
        .collect();
    let events: Vec<_> = node
        .handlers
        .iter()
        .map(|h| plan.handler(h).event as u8)
        .collect();
    let error = k::bytes("reach_admit", |dst| {
        k::web_reach_admit(node.node_type, &events, &bindings, dst).unwrap()
    });
    if error.is_empty() {
        Ok(())
    } else {
        Err(error)
    }
}
pub(crate) fn runtime(
    rows: bool,
    contained: bool,
    retire: bool,
    (measured, tail): (bool, bool),
    start: bool,
    margin: bool,
    uniform: Option<EdgeMargin>,
) -> String {
    let opts = k::flags(&[rows, contained, retire, measured, tail, start, margin]);
    let (tag, a, b) = pack(uniform);
    k::bytes("reach", |dst| {
        k::web_reach_runtime(opts, tag, a, b, dst).unwrap()
    })
}
