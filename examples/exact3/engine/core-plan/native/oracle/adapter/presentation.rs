// The bridge projects only plan, code, sites and selection facts.
use crate::native_abi as k;
use exact_plan::{BindingsRow, NodesId, NodesRow, Opcode, Plan, StrId};
use exact_scene::TransitionTiming;
use exact_schema::PropId;

pub type Policies = Box<[(u32, Presentation)]>;
#[derive(Debug, Default, Clone, Copy)]
pub struct Presentation {
    pub continuous: bool,
    pub selection: Option<bool>,
    pub rotation: Option<([f32; 3], f32)>,
    pub touch: u32,
    pub transitions: u32,
    pub timing: [TransitionTiming; 4],
    pub layout: TransitionTiming,
    pub background: TransitionTiming,
    pub depth: u32,
    pub photo: bool,
    pub target: bool,
}
fn angle(a: u64) -> Option<f32> {
    (a >> 32 != 0).then(|| f32::from_bits(a as u32))
}
impl Presentation {
    pub fn planar_rotation(self) -> Option<f32> {
        let ([x, y, z], a) = self.rotation.unwrap_or_default();
        angle(
            k::cp_presentation_policy_planar_rotation(
                self.rotation.is_some(),
                x.to_bits(),
                y.to_bits(),
                z.to_bits(),
                a.to_bits(),
            )
            .unwrap(),
        )
    }
    pub fn styled(self) -> bool {
        k::cp_presentation_styled(
            self.rotation.is_some(),
            self.rotation.unwrap_or_default().1.to_bits(),
            self.continuous,
            self.touch,
            self.transitions,
            self.target,
        )
        .unwrap()
    }
}
pub fn hears_pan(p: &Plan) -> bool {
    k::cp_presentation_hears_pan(&p.handlers.iter().map(|h| h.event as u8).collect::<Vec<_>>())
        .unwrap()
}
pub fn selects(b: &BindingsRow) -> bool {
    k::cp_presentation_selects(b.kind as u32, b.id.into()).unwrap()
}
const WIDTH: usize = 75;
use crate::native_tables::packed;
#[derive(Default)]
struct Input {
    declarations: Vec<u32>,
    bytes: Vec<u8>,
    ends: Vec<u32>,
}
impl Input {
    fn append(&mut self, p: &Plan, b: &BindingsRow, node: u32) {
        let direct = crate::direct(p.code(b.expr), Opcode::Str);
        let request = k::cp_presentation_request(packed(b), direct.is_some()).unwrap();
        let base = self.bytes.len();
        let (tag, number) = match request {
            0 => (0, 0),
            1 => match crate::code::Scan::default().literal(p.code(b.expr)) {
                Ok(crate::code::Value::Str(i)) => {
                    self.bytes.extend_from_slice(p.str(i).as_bytes());
                    (1, 0)
                }
                Ok(crate::code::Value::Number(n)) => (2, n.to_bits()),
                _ => (0, 0),
            },
            2 => {
                self.bytes
                    .extend_from_slice(p.str(StrId(direct.unwrap())).as_bytes());
                (1, 0)
            }
            3 => {
                let closed = crate::code::guarded_values::<{ u32::MAX }>(p, b, |v| {
                    self.bytes.extend_from_slice(v.as_str()?.as_bytes());
                    self.ends
                        .push((self.bytes.len() - base).try_into().unwrap());
                    Some(())
                });
                (if closed.is_some() { 3 } else { 0 }, 0)
            }
            _ => unreachable!(),
        };
        self.declarations.extend([
            node,
            packed(b),
            tag,
            number as u32,
            (number >> 32) as u32,
            self.bytes.len().try_into().unwrap(),
            self.ends.len().try_into().unwrap(),
        ]);
    }
}
fn style(p: &Plan, b: &BindingsRow, row: &mut [u32]) -> bool {
    let mut input = Input::default();
    input.append(p, b, 0);
    let d = &input.declarations;
    k::cp_presentation_style(
        b.id.into(),
        d[2],
        d[3] as u64 | (d[4] as u64) << 32,
        &input.bytes,
        &input.ends,
        row,
    )
    .unwrap()
}
fn requested(bindings: &[BindingsRow], mode: u32) -> impl Iterator<Item = &BindingsRow> {
    let codes = bindings.iter().map(packed).collect::<Vec<_>>();
    let mut start = 0;
    std::iter::from_fn(move || {
        let idx = k::cp_presentation_next(&codes, start, mode).unwrap();
        let b = bindings.get(idx as usize)?;
        start = idx + 1;
        Some(b)
    })
}
pub fn carries(p: &Plan, b: &BindingsRow) -> bool {
    let ok = style(p, b, &mut [0; WIDTH]);
    k::cp_presentation_carries(b.kind as u32, b.id.into(), ok).unwrap()
}
pub fn uses_layout_motion(p: &Plan) -> bool {
    let all = p.bindings.iter().collect::<Vec<_>>();
    let masks = requested(&all, 0)
        .map(|b| {
            let mut r = [0; WIDTH];
            if style(p, b, &mut r) {
                r[4]
            } else {
                0
            }
        })
        .collect::<Vec<_>>();
    k::cp_presentation_uses_layout_motion(&masks).unwrap()
}
pub(crate) fn android_motion_refusal(
    p: &Plan,
    b: &BindingsRow,
    painted: bool,
) -> Option<&'static str> {
    let mut row = [0; WIDTH];
    let ok = style(p, b, &mut row);
    match k::cp_presentation_android_motion_refusal(b.kind as u32, b.id.into(), painted, ok, &row)
        .unwrap()
    {
        0 => None,
        1 => Some("value.style.layout_transition"),
        2 => Some("value.style.rotate"),
        3 => Some("value.style.rotate_axis"),
        _ => unreachable!(),
    }
}
pub(crate) fn appkit_transition(p: &Plan, b: &BindingsRow) -> bool {
    let mut row = [0; WIDTH];
    let ok = style(p, b, &mut row);
    k::cp_presentation_appkit_transition(ok, row[4]).unwrap()
}
pub fn planar_rotation(p: &Plan, b: &BindingsRow) -> Option<f32> {
    let mut row = [0; WIDTH];
    let ok = style(p, b, &mut row);
    angle(k::cp_presentation_planar_rotation(b.kind as u32, b.id.into(), ok, &row).unwrap())
}
fn project(p: &Plan) -> (Vec<u32>, Vec<u8>) {
    let mut nodes = Vec::new();
    let mut events = Vec::new();
    for (i, n) in p.nodes.iter().enumerate() {
        let literal = |id| crate::sites::literal_prop(p, &n, id).map_or(u32::MAX, |x| x.0);
        let order = n
            .bindings
            .iter()
            .map(|id| packed(&p.binding(id)))
            .collect::<Vec<_>>();
        let flags = k::cp_native_drag_flags(&order).unwrap();
        events.extend(n.handlers.iter().map(|h| p.handler(h).event as u8));
        nodes.extend([
            crate::sites::enclosing(p, NodesId(i as u32)).map_or(u32::MAX, |x| x.0),
            literal(PropId::Id),
            literal(PropId::HeightDragFor),
            literal(PropId::TransformDragFor),
            flags,
            crate::style_selection::selection_boundary(p, &n).map_or(2, u32::from),
            events.len().try_into().unwrap(),
        ]);
    }
    (nodes, events)
}
pub fn invalid_handles(p: &Plan) -> impl Iterator<Item = (u32, &'static str)> + '_ {
    let (nodes, events) = project(p);
    let mut dst = vec![0; p.nodes.len() * 2];
    let result = k::cp_presentation_invalid_handles(&nodes, &events, &mut dst).unwrap();
    assert_eq!(result as u32, 0);
    (0..(result >> 32) as usize).map(move |i| {
        (
            dst[i * 2],
            if dst[i * 2 + 1] == 76 {
                "transformDragFor"
            } else {
                "heightDragFor"
            },
        )
    })
}
fn unpack(row: &[u32]) -> Presentation {
    let f = |i: usize| f32::from_bits(row[i]);
    let timing = |at: usize| TransitionTiming {
        duration: f(at),
        delay: f(at + 1),
        curve: row[at + 2],
        x1: f(at + 3),
        y1: f(at + 4),
        x2: f(at + 5),
        y2: f(at + 6),
        stiffness: f(at + 7),
        damping: f(at + 8),
        mass: f(at + 9),
    };
    Presentation {
        continuous: row[0] != 0,
        selection: (row[1] != 2).then_some(row[1] != 0),
        rotation: (row[2] != 0).then(|| ([f(11), f(12), f(13)], f(14))),
        touch: row[3],
        transitions: row[4],
        timing: std::array::from_fn(|i| timing(row[5] as usize + i * 10)),
        layout: timing(row[6] as usize),
        background: timing(row[7] as usize),
        depth: row[8],
        photo: row[9] != 0,
        target: row[10] != 0,
    }
}
pub fn resolve(p: &Plan) -> Policies {
    let (nodes, events) = project(p);
    let mut ids = vec![0; p.nodes.len()];
    let mut rows = vec![0; p.nodes.len() * WIDTH];
    let mut input = Input::default();
    for (i, n) in p.nodes.iter().enumerate() {
        for id in n.bindings.iter() {
            input.append(p, &p.binding(id), i as u32);
        }
    }
    let result = k::cp_presentation_build(
        &nodes,
        &events,
        crate::uses_selection_group(p),
        &input.declarations,
        &input.bytes,
        &input.ends,
        &mut rows,
        &mut ids,
    )
    .unwrap();
    assert_eq!(result as u32, 0);
    ids[..(result >> 32) as usize]
        .iter()
        .map(|&i| (i, unpack(&rows[i as usize * WIDTH..])))
        .collect()
}
pub fn scale_origin(p: &Plan, n: &NodesRow, b: &BindingsRow) -> bool {
    let bindings = n
        .bindings
        .iter()
        .map(|id| crate::native_tables::packed(&p.binding(id)))
        .collect::<Vec<_>>();
    k::cp_presentation_scale_origin(
        b.kind as u32,
        b.id.into(),
        crate::direct(p.code(b.expr), Opcode::Str).is_some(),
        has_gesture(p, n),
        &bindings,
    )
    .unwrap()
}
pub fn has_gesture(p: &Plan, n: &NodesRow) -> bool {
    use exact_plan::{bytecode::instructions, Stdlib, TypesId};
    let all = n
        .bindings
        .iter()
        .map(|id| p.binding(id))
        .collect::<Vec<_>>();
    let found = requested(&all, 1).any(|b| {
        let mut code = Vec::new();
        let mut text = Vec::new();
        for item in instructions(p.code(b.expr)) {
            let Ok(op) = item else {
                code.extend([0, 255, 0, 0]);
                break;
            };
            let mut arg = op.args[0] as u32;
            let aux = match op.op {
                Opcode::Str => {
                    let s = p.str(StrId(arg));
                    arg = text.len().try_into().unwrap();
                    text.extend_from_slice(s.as_bytes());
                    text.len().try_into().unwrap()
                }
                Opcode::Record => p.type_(TypesId(arg)).fields.len,
                Opcode::Call => Stdlib::from_wire(arg as u8).map_or(u32::MAX, |f| f.arity() as u32),
                _ => 0,
            };
            code.extend([op.pc as u32, op.op as u32, arg, aux]);
        }
        k::cp_presentation_has_gesture(&code, &text, &mut vec![0; code.len() / 4]).unwrap()
    });
    found
}
