// Copy only storage representations. No selection decisions cross this bridge.
use exact_plan::Plan;

pub struct Views {
    pub nodes: Vec<u8>,
    pub bindings: Vec<u8>,
    pub events: Vec<u8>,
    pub text: Vec<u8>,
    pub spans: Vec<u8>,
    pub derives: Vec<u32>,
}

pub fn project(p: &Plan) -> Views {
    let mut nodes = Vec::new();
    for n in p.nodes.iter() {
        nodes.push(n.node_type);
        for v in [n.parent.map(|i| i.0).unwrap_or(u32::MAX), n.arm.map(|i| i.0).unwrap_or(u32::MAX),
                  n.order, n.bindings.start, n.bindings.len, n.handlers.start, n.handlers.len,
                  n.surface.map(|i| i.0).unwrap_or(u32::MAX)] {
            nodes.extend(v.to_le_bytes());
        }
    }
    let mut bindings = Vec::new();
    for b in p.bindings.iter() {
        bindings.push(b.kind as u8);
        bindings.extend(b.id.to_le_bytes());
        bindings.extend(b.expr.offset.to_le_bytes());
        bindings.extend(b.expr.len.to_le_bytes());
        bindings.push(u8::from(b.written));
    }
    let events = p.handlers.iter().map(|h| h.event as u8).collect::<Vec<_>>();
    let mut text = Vec::new();
    let mut spans = Vec::new();
    for s in p.strings.iter() {
        spans.extend((text.len() as u32).to_le_bytes());
        spans.extend((s.len() as u32).to_le_bytes());
        text.extend_from_slice(s.as_bytes());
    }
    let derives = p.derives.iter().flat_map(|d| [d.body.offset, d.body.len,
        d.owner.map(|x| x.0).unwrap_or(u32::MAX), d.unsettled as u32, d.ty.0]).collect::<Vec<_>>();
    Views { nodes, bindings, events, text, spans, derives }
}
