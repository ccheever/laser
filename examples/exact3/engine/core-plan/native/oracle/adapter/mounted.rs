// Typed edges for the exact_native scene. The generated constant table
// supplies the only data consumed during const-generic construction.
use super::{k, packed, Domain};
use exact_core::scene_delta::{columns::Value, Properties};
use exact_plan::{BindingsRow, Plan};
use exact_scene::{FieldHints, Side, Sides};
use exact_schema::PropId;
include!("dispatch.rs");
pub const fn available(mask: u8, slot: usize) -> bool {
    SLOTS[mask as usize][slot] != u32::MAX
}

#[derive(Default)]
pub struct CommandTargets {
    rows: Vec<u32>,
    pool: Vec<u8>,
}
impl CommandTargets {
    pub fn record(&mut self, id: String, node: u32) {
        if self.rows.is_empty() {
            self.rows.resize(2, 0);
        }
        loop {
            match k::cp_command_targets_record(&mut self.rows, &mut self.pool, id.as_bytes(), node)
                .unwrap()
            {
                0 => return,
                2 => {
                    self.rows.resize(self.rows.len() * 2, 0);
                    self.pool.resize(self.pool.len() * 2 + id.len(), 0);
                }
                _ => unreachable!(),
            }
        }
    }
    pub fn resolve(&self, id: &str) -> Option<u32> {
        let v = k::cp_command_targets_resolve(&self.rows, &self.pool, id.as_bytes()).unwrap();
        (v >> 32 != 0).then_some(v as u32)
    }
    pub fn is_empty(&self) -> bool {
        k::cp_command_targets_is_empty(if self.rows.is_empty() {
            &[0; 2]
        } else {
            &self.rows
        })
        .unwrap()
    }
}
impl Domain {
    fn words(&mut self, p: &Plan, b: &BindingsRow, numeric: bool) -> bool {
        let save = |s: &str| {
            self.bytes.extend_from_slice(s.as_bytes());
            self.ends.push(self.bytes.len().try_into().unwrap());
            true
        };
        if numeric {
            crate::code::word_domain::<false>(p, b, save)
        } else {
            crate::code::word_domain::<true>(p, b, save)
        }
    }
}
fn targets(p: &Plan) -> (Domain, bool, bool) {
    let mut names = Domain::default();
    let mut open = false;
    let mut any = false;
    for n in p.nodes.iter() {
        let ids = n.bindings.iter().collect::<Vec<_>>();
        let facts = ids
            .iter()
            .map(|&id| packed(&p.binding(id)))
            .collect::<Vec<_>>();
        let index = k::cp_native_last_id(&facts).unwrap();
        if let Some(&id) = ids.get(index as usize) {
            any = true;
            open |= !names.words(p, &p.binding(id), true);
        }
    }
    (names, open, any)
}
pub fn check<const MASK: u8>(p: &Plan, uikit: bool, a: &mut crate::Admission) {
    let mut names = None;
    let empty = (Domain::default(), false, false);
    for n in p.nodes.iter() {
        for id in n.bindings.iter() {
            let b = p.binding(id);
            let mode =
                k::cp_native_domain_request(MASK.into(), packed(&b), n.node_type.into()).unwrap();
            let mut ty = "";
            match mode {
                0 => continue,
                3 => {
                    super::check_sheet(p, &n, &b, uikit, a);
                    continue;
                }
                4 => ty = crate::sites::literal_prop(p, &n, PropId::Type).map_or("", |i| p.str(i)),
                _ => {}
            }
            let (declared, open, any) = if mode == 2 {
                &*names.get_or_insert_with(|| targets(p))
            } else {
                &empty
            };
            let mut values = Domain::default();
            let closed = values.words(p, &b, mode == 2);
            match k::cp_native_tables_admit(
                MASK.into(),
                b.id.into(),
                n.node_type.into(),
                cfg!(exact_host_appkit),
                ty.as_bytes(),
                closed,
                &values.bytes,
                &values.ends,
                &declared.bytes,
                &declared.ends,
                *open,
                *any,
                0,
            )
            .unwrap()
            {
                0 => {}
                1 => *a.missing.entry(crate::binding_name(&b)).or_default() += 1,
                2 => a.count(format!("value.{}", crate::binding_name(&b)), 1, false),
                _ => unreachable!(),
            }
        }
    }
}
pub type Reader = fn(&Properties, u32, &mut Sides) -> Result<(), String>;
pub type Field = fn(&Properties, &str, &mut FieldHints) -> Result<(), String>;
pub type Effect = fn(u32, Option<f32>, Option<bool>, bool, &mut Sides);
pub type Dialog = fn(&Properties) -> Result<(u32, String, u32), String>;
pub type Part = fn(&Properties) -> Result<(Option<u32>, bool), String>;
pub type Snap = fn(
    &exact_core::CoreSession,
    exact_core::SlotId,
    u32,
    u8,
    [f32; 4],
    Option<(u32, u8, [f32; 2])>,
    &mut Sides,
);

fn read(
    props: &Properties,
    token: u32,
    node: u32,
    ty: &str,
    row: &mut [u32],
) -> Result<Option<Vec<u8>>, String> {
    let mut pool = Vec::new();
    let mut spans = Vec::new();
    let mut flags = Vec::new();
    let mut keys = Vec::new();
    for i in 0.. {
        let req = k::cp_native_property(token, i).unwrap();
        if req == 0 {
            break;
        }
        if req >> 16 != 0 {
            flags.push(props.flag(req as u16).map_or(0, |x| 1 + u8::from(x)));
            continue;
        }
        keys.push(req);
        if let Some(Value::Str(word)) = props.carried().and_then(|set| set.get(req as u16).cloned())
        {
            spans.push(pool.len().try_into().unwrap());
            pool.extend_from_slice(word.try_string().map_err(|e| format!("{e:?}"))?.as_bytes());
            spans.push(pool.len().try_into().unwrap());
        } else {
            spans.extend([u32::MAX; 2]);
        }
    }
    let reply =
        k::cp_native_mounted(token, node, ty.as_bytes(), &pool, &spans, &flags, row).unwrap();
    let status = reply as u32;
    if status != 0 {
        let key = if status == 513 || status == 514 {
            252
        } else {
            status
        };
        let at = keys.iter().position(|&n| n == key).unwrap() * 2;
        let word = &pool[spans[at] as usize..spans[at + 1] as usize];
        let size = k::cp_native_error(status, word, &mut []).unwrap();
        let mut bytes = vec![0; size as usize];
        k::cp_native_error(status, word, &mut bytes).unwrap();
        return Err(String::from_utf8(bytes).unwrap());
    }
    Ok((reply >> 32 != 0).then_some(pool))
}
pub fn field(props: &Properties, ty: &str, r: &mut FieldHints) -> Result<(), String> {
    let mut d = [
        r.node,
        r.capitalization,
        r.keyboard,
        r.returnkey,
        r.content,
        r.correction_off,
        r.spelling_off,
        r.multiple,
        r.markdown,
        r.content_sizing,
        r.substitutions_off,
    ];
    let reply = read(props, 1, 0, ty, &mut d);
    [
        r.node,
        r.capitalization,
        r.keyboard,
        r.returnkey,
        r.content,
        r.correction_off,
        r.spelling_off,
        r.multiple,
        r.markdown,
        r.content_sizing,
        r.substitutions_off,
    ] = d;
    reply.map(|_| ())
}
pub fn dialog(props: &Properties) -> Result<(u32, String, u32), String> {
    let mut d = [0; 4];
    let pool = read(props, 16, 0, "", &mut d)?.unwrap();
    Ok((
        d[0],
        String::from_utf8(pool[d[1] as usize..(d[1] + d[2]) as usize].to_vec()).unwrap(),
        d[3],
    ))
}
pub fn part(props: &Properties) -> Result<(Option<u32>, bool), String> {
    let mut d = [0; 2];
    read(props, 32, 0, "", &mut d)?;
    Ok(((d[0] != 0).then_some(d[0]), d[1] != 0))
}
pub fn viewport(props: &Properties, node: u32, sides: &mut Sides) -> Result<(), String> {
    let mut d = [0; 3];
    if read(props, 2, node, "", &mut d)?.is_some() {
        let row = exact_scene::ViewportFit::new(d[0], d[1]);
        exact_scene::ViewportFit::of_mut(sides).insert(row.key(), (row, String::new()));
    }
    Ok(())
}
#[cfg(exact_scene_admission)]
pub fn title(props: &Properties, node: u32, sides: &mut Sides) -> Result<(), String> {
    let mut d = [0; 3];
    if let Some(value) = read(props, 4, node, "", &mut d)? {
        let row = exact_scene::DocumentTitle::new(d[0]);
        exact_scene::DocumentTitle::of_mut(sides)
            .insert(row.key(), (row, String::from_utf8(value).unwrap()));
    }
    Ok(())
}
pub fn effect(
    node: u32,
    opacity: Option<f32>,
    interactive: Option<bool>,
    styled: bool,
    sides: &mut Sides,
) {
    let mut d = [u32::MAX; 4];
    assert_eq!(
        k::cp_native_effect(
            node,
            opacity.is_some(),
            opacity.unwrap_or_default().to_bits(),
            interactive.map_or(2, u32::from),
            styled,
            &mut d
        )
        .unwrap(),
        0
    );
    if d[2] != u32::MAX {
        let row = exact_scene::Effect::new(d[0], f32::from_bits(d[1]), d[2], d[3]);
        exact_scene::Effect::of_mut(sides).insert(row.key(), (row, String::new()));
    }
}
pub fn snap(
    core: &exact_core::CoreSession,
    slot: exact_core::SlotId,
    node: u32,
    snap: u8,
    frame: [f32; 4],
    port: Option<(u32, u8, [f32; 2])>,
    sides: &mut Sides,
) {
    let mut d = [0; 16];
    let (owner, ty, [dx, dy]) = port.unwrap_or_default();
    assert_eq!(
        k::cp_native_snap(
            node,
            snap,
            frame[2],
            frame[3],
            port.is_some(),
            owner,
            ty,
            dx,
            dy,
            &super::scroll_edges(core, slot, false),
            &super::scroll_edges(core, slot, true),
            &mut d
        )
        .unwrap(),
        0
    );
    let f = |i: usize| f32::from_bits(d[i]);
    if d[0] & 1 != 0 {
        let row = exact_scene::SnapPort::new(d[1], d[2], d[3], f(4), f(5), f(6), f(7));
        exact_scene::SnapPort::of_mut(sides).insert(row.key(), (row, String::new()));
    }
    if d[0] & 2 != 0 {
        let row = exact_scene::SnapArea::new(d[8], d[9], d[10], d[11], f(12), f(13), f(14), f(15));
        exact_scene::SnapArea::of_mut(sides).insert(row.key(), (row, String::new()));
    }
}
