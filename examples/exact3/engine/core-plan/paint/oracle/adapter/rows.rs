use core::cell::RefCell;
use exact_core::{
    scene_delta::{Field, TextNode},
    style_ir::literal::Literal,
    CoreFault, SlotId, Turn,
};
use exact_plan::{BindingsId, BindingsRow, Value};

const NONE: u32 = u32::MAX;
fn key(pool: &mut TextPool, v: &Value) -> [u32; 3] {
    match v {
        Value::Option(None) => [0, 0, 0],
        Value::Number(n) => [1, n.to_bits() as u32, (n.to_bits() >> 32) as u32],
        _ => match v.as_str() {
            Some(s) => [2, intern(pool, s), 0],
            None => [3, 0, 0],
        },
    }
}
// Reserve room for another directory entry. K maintains the count,
// hashes, chains and stable ids, including relinking after growth.
fn reserve_index(index: &mut Vec<u32>) {
    let count = index.get(1).copied().unwrap_or(0) as usize;
    let required = 2 + 4 * (count + 1);
    if required > index.len() {
        index.resize(2 + 4 * (count + 1).next_power_of_two(), 0);
    }
}
#[derive(Default)]
pub(crate) struct TextPool {
    bytes: Vec<u8>,
    index: Vec<u32>,
}
impl TextPool {
    pub(crate) fn find(&self, s: &str) -> u32 {
        k::cp_paint_text_find(&self.bytes, &self.index, s.as_bytes()).unwrap()
    }
    #[cfg(cp_adapter)]
    pub(crate) fn used(&self) -> usize {
        self.bytes.len()
    }
}
pub(crate) fn intern(pool: &mut TextPool, s: &str) -> u32 {
    reserve_index(&mut pool.index);
    pool.bytes.resize(pool.bytes.len().max(4) + 4 + s.len(), 0);
    let id = k::cp_paint_text(&mut pool.bytes, &mut pool.index, s.as_bytes(), true).unwrap();
    assert_ne!(id, NONE);
    pool.bytes
        .truncate(u32::from_le_bytes(pool.bytes[..4].try_into().unwrap()) as usize);
    id
}

// The K pool owns canonical byte ranges and allocates ids. Typed Rust
// views are retained only for returning the original lifetime-bound API.
struct Payloads {
    handles: Vec<u32>,
    index: Vec<u32>,
    bytes: Vec<u8>,
    views: Vec<Declaration>,
    first: u32,
}
impl Payloads {
    fn new(first: u32) -> Self {
        let mut handles = vec![0; 5];
        assert_eq!(k::cp_paint_lifetime(&mut handles, 1, 0).unwrap(), 0);
        assert_eq!(k::cp_paint_lifetime(&mut handles, 1, 1).unwrap(), 0);
        Self {
            handles,
            index: Vec::new(),
            bytes: Vec::new(),
            views: Vec::new(),
            first,
        }
    }
    fn retain(&mut self, tag: u32, payload: &[u8], view: &Declaration) -> u32 {
        reserve_index(&mut self.index);
        self.handles.resize(5 + 3 * (self.views.len() + 1), 0);
        self.bytes
            .resize(self.handles[1] as usize + payload.len(), 0);
        let mut id = [NONE];
        assert_eq!(
            k::cp_paint_retain(
                &mut self.handles,
                &mut self.index,
                &mut self.bytes,
                1,
                tag,
                payload,
                &mut id
            )
            .unwrap(),
            0
        );
        if id[0] as usize == self.views.len() {
            self.views.push(view.clone());
        }
        self.first + id[0]
    }
    fn view(&self, kind: u32, index: u32) -> &Declaration {
        let id = index - self.first;
        let mut span = [0; 2];
        assert_eq!(
            k::cp_paint_resolve(&self.handles, &self.bytes, 1, kind, id, &mut span).unwrap(),
            0
        );
        &self.views[id as usize]
    }
    fn encode(&mut self, d: &Declaration) -> [u32; 7] {
        use Declaration as D;
        let mut row = [0; 7];
        match d {
            D::Paint(op) => {
                row[0] = 8;
                row[1..].copy_from_slice(&op.apply);
            }
            D::Clear => row[0] = 1,
            D::EmptyShadow => row[0] = 2,
            D::Palette(p) => {
                row[0] = 3;
                let bytes: Vec<_> = p.iter().flatten().flat_map(|x| x.to_le_bytes()).collect();
                row[1] = self.retain(3, &bytes, d);
            }
            D::Shadows(s) => {
                row[0] = 4;
                row[1] = self.retain(4, s.wire(), d);
            }
            D::Gradient(g) => {
                row[0] = 5;
                row[1] = if let Some(g) = g {
                    let mut data: Vec<_> = g.axis.iter().flat_map(|x| x.to_le_bytes()).collect();
                    data.push(g.corner as u8);
                    for r in &g.ramps {
                        data.extend((r.len() as u32).to_le_bytes());
                    }
                    for r in &g.ramps {
                        data.extend(r.iter().flatten().flat_map(|v| v.to_le_bytes()));
                    }
                    self.retain(5, &data, d)
                } else {
                    NONE
                };
            }
            D::EmptyAnim(exit) => {
                row[0] = 6;
                row[1] = *exit as u32;
            }
            D::KeyframeAnims(a) => {
                row[0] = 7;
                row[1] = self.retain(7, a.wire(), d);
                row[2] = a.is_exit() as u32;
            }
            D::PlaceholderColour([a, b]) => {
                row[0] = 9;
                row[1] = *a;
                row[2] = *b;
            }
            D::Set(_) => row[0] = 0,
            D::Invalid(_) => row[0] = 10,
        }
        row
    }
}
impl Drop for Payloads {
    fn drop(&mut self) {
        assert_eq!(k::cp_paint_lifetime(&mut self.handles, 1, 3).unwrap(), 0);
        assert_eq!(k::cp_paint_lifetime(&mut self.handles, 1, 2).unwrap(), 0);
    }
}

fn choices<const ROWS: u32>(
    p: &Plan,
    b: &BindingsRow,
    parse: StyleLink,
    pool: &mut TextPool,
    views: &mut Payloads,
    ops: &mut Vec<u32>,
) -> Option<Vec<u32>> {
    let forms = crate::guarded_forms::<ROWS>(p, b, parse)?;
    let mut keys = vec![0; 2 + 6 * forms.len()];
    let mut inputs = Vec::with_capacity(5 * forms.len());
    for (v, d) in forms {
        inputs.extend(key(pool, &v));
        let alias = v.as_str().and_then(|s| crate::theme::fixed_literal(p, s));
        inputs.push(alias.map_or(NONE, |s| intern(pool, s)));
        inputs.push((ops.len() / 7).try_into().unwrap());
        ops.extend(views.encode(&d));
    }
    let status = k::cp_paint_bind(&inputs, ops, &mut keys).unwrap();
    assert_ne!(status, 2);
    (status == 0).then_some(keys)
}

struct Dynamic {
    pool: TextPool,
    store: Vec<u32>,
    map: Vec<u32>,
    views: Payloads,
}
pub struct PaintRows {
    rows: Vec<u32>,
    ops: Vec<u32>,
    ids: Vec<u32>,
    keys: Vec<u32>,
    registry: Vec<u32>,
    index: Vec<u32>,
    views: Payloads,
    dynamic: RefCell<Dynamic>,
    parse: Option<StyleLink>,
}
fn supported(b: &BindingsRow) -> bool {
    matches!(
        crate::support::lookup(&crate::binding_name(b)),
        Some(crate::support::Lower::Paint(_) | crate::support::Lower::PlaceholderColour)
    )
}
fn prepare<const BOUND: bool, const DYNAMIC: bool, const ROWS: u32>(
    p: &Plan,
    parse: StyleLink,
    metric: Option<MetricLink>,
    column: Option<crate::StyleColumn>,
) -> Option<PaintRows> {
    let unit = ((ROWS as u64) << 32) + (BOUND as u64) + (DYNAMIC as u64);
    let mut views = Payloads::new(0);
    let (mut pool, mut ops, mut ids, mut keys) =
        (TextPool::default(), Vec::new(), Vec::new(), Vec::new());
    let mut registry = vec![0];
    let mut index = Vec::new();
    let mut bindings = Vec::new();
    for (node_index, node) in p.nodes.iter().enumerate() {
        let node_id = u32::try_from(node_index).unwrap();
        for id in node.bindings.iter() {
            let b = p.binding(id);
            let ord = b.id as u32;
            let written = b.written as u32;
            let unread = if crate::support::unread_style::<ROWS>(b.id) {
                ROWS
            } else {
                0
            };
            let mut phase = 0;
            let (mut literal, mut d, mut table) = (None, None, None);
            let mut found = false;
            let mut text = false;
            loop {
                phase = k::cp_paint_link_step(
                    unit,
                    b.kind == BindingKind::Style,
                    unread,
                    phase,
                    found,
                    text,
                    metric.is_some(),
                    column.is_some(),
                )
                .unwrap();
                match phase {
                    0 => break,
                    1 => {
                        literal = crate::literal_value(p, &b);
                        found = literal.is_some();
                        text = literal.as_ref().and_then(Value::as_str).is_some();
                    }
                    2 => {
                        if let Some(s) = literal
                            .as_ref()
                            .and_then(Value::as_str)
                            .and_then(|s| crate::theme::any_token(p, s))
                        {
                            literal = Some(Value::str(s));
                        }
                    }
                    3 => {
                        d = metric?(p, &b, literal.as_ref()?, column?);
                        found = d.is_some();
                    }
                    4 => {
                        d = parse(p, &b, literal.as_ref()?);
                        found = d.is_some();
                    }
                    5 => {
                        table = choices::<ROWS>(p, &b, parse, &mut pool, &mut views, &mut ops);
                        found = table.is_some();
                    }
                    6 => found = crate::code::guarded_values::<ROWS>(p, &b, |_| Some(())).is_some(),
                    7 => found = supported(&b),
                    8 => {
                        let op = (ops.len() / 7) as u32;
                        ops.extend(views.encode(d.as_ref()?));
                        bindings.extend([node_id, ord, 5, op, 0, written, NONE, unread]);
                        break;
                    }
                    9 => {
                        let t = table.take()?;
                        let first = ids.len() as u32;
                        ids.resize(ids.len() + t[1] as usize, 0);
                        assert_eq!(k::cp_paint_choices(&t, &mut ids, first).unwrap(), 0);
                        let regional = node.arm.is_some() || !p.regions.is_empty();
                        if regional {
                            reserve_index(&mut index);
                            registry.resize(1 + 5 * (registry[0] as usize + 1), 0);
                            assert_eq!(
                                k::cp_paint_register(
                                    &mut registry,
                                    &mut index,
                                    node_id,
                                    ord,
                                    keys.len() as u32,
                                    NONE,
                                    written
                                )
                                .unwrap(),
                                0
                            );
                            keys.extend_from_slice(&t);
                        }
                        bindings.extend([
                            node_id,
                            ord,
                            9 + 16 * regional as u32,
                            first,
                            t[1],
                            written,
                            NONE,
                            unread,
                        ]);
                        break;
                    }
                    10 => {
                        reserve_index(&mut index);
                        registry.resize(1 + 5 * (registry[0] as usize + 1), 0);
                        assert_eq!(
                            k::cp_paint_register(
                                &mut registry,
                                &mut index,
                                node_id,
                                ord,
                                NONE,
                                id.0,
                                written
                            )
                            .unwrap(),
                            0
                        );
                        bindings.extend([node_id, ord, 65, id.0, 0, written, NONE, unread]);
                        break;
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
    let mut rows = vec![0; 4 + 6 * (bindings.len() / 8)];
    assert_eq!(
        k::cp_paint_prepare(unit, &bindings, &ops, &ids, &mut rows).unwrap(),
        0
    );
    if rows[0] == 0 {
        return None;
    }
    rows.truncate(4 + rows[0] as usize * 6);
    let dynamic = RefCell::new(Dynamic {
        pool,
        store: vec![0],
        map: Vec::new(),
        views: Payloads::new(views.views.len() as u32),
    });
    let parse = (rows[3] & 2 != 0).then_some(parse);
    Some(PaintRows {
        rows,
        ops,
        ids,
        keys,
        registry,
        index,
        views,
        dynamic,
        parse,
    })
}

impl PaintRows {
    pub(crate) fn has_regional(&self) -> bool {
        self.rows[3] != 0
    }
    pub(crate) fn regional_choice(
        &self,
        p: &Plan,
        node: u32,
        ordinal: u16,
        value: Literal<'_>,
    ) -> Option<u32> {
        let v = match value {
            Literal::Number(n) => Value::Number(n),
            Literal::Bool(b) => Value::Bool(b),
            Literal::Str(s) => Value::str(s),
        };
        self.choice_index(p, node, ordinal, &v)
    }
    fn choice_index(&self, p: &Plan, node: u32, ord: u16, v: &Value) -> Option<u32> {
        let d = &mut *self.dynamic.borrow_mut();
        reserve_index(&mut d.map);
        let [kind, lo, hi] = key(&mut d.pool, v);
        let mut answer = [NONE];
        let mut parsed = None;
        loop {
            let status = k::cp_paint_regional_choice(
                &self.registry,
                &self.index,
                &self.keys,
                node,
                ord.into(),
                kind,
                lo,
                hi,
                parsed
                    .as_ref()
                    .map_or(&[][..], |op: &[u32; 7]| op.as_slice()),
                &mut d.store,
                &mut d.map,
                &mut answer,
            )
            .unwrap();
            match status {
                0 => return Some(answer[0]),
                1 => return None,
                2 => {
                    let len = d.store.len();
                    d.store.resize(len + 12, 0);
                }
                3 => {
                    let decl = (self.parse?)(p, &p.binding(BindingsId(answer[0])), v)?;
                    parsed = Some(d.views.encode(&decl));
                }
                _ => unreachable!(),
            }
        }
    }
    pub(crate) fn intern_binding(&self, p: &Plan, b: &BindingsRow, v: &Value) -> Option<u32> {
        self.parse?;
        let d = &mut *self.dynamic.borrow_mut();
        reserve_index(&mut d.map);
        let [kind, lo, hi] = key(&mut d.pool, v);
        let mut answer = [NONE];
        let mut parsed = None;
        loop {
            let status = k::cp_paint_intern_binding(
                &mut d.store,
                &mut d.map,
                b.id.into(),
                b.written as u32,
                kind,
                lo,
                hi,
                parsed
                    .as_ref()
                    .map_or(&[][..], |op: &[u32; 7]| op.as_slice()),
                &mut answer,
            )
            .unwrap();
            match status {
                0 => return Some(answer[0]),
                1 => return None,
                2 => {
                    let len = d.store.len();
                    d.store.resize(len + 12, 0);
                }
                3 => {
                    parsed = Some(d.views.encode(&(self.parse?)(p, b, v)?));
                }
                _ => unreachable!(),
            }
        }
    }
    pub(crate) fn publish_host_style(
        &self,
        p: &Plan,
        node: u32,
        ord: u16,
        v: &Value,
        turn: &mut Turn<'_>,
        site: SlotId,
    ) -> Result<(), CoreFault> {
        let b = k::cp_paint_inline_binding(&self.registry, &self.index, node, ord.into()).unwrap();
        if b != NONE {
            return self.inline(p, &p.binding(BindingsId(b)), ord, v, turn, site, None);
        }
        publish(turn, site, ord, self.choice_index(p, node, ord, v))
    }
    fn inline(
        &self,
        p: &Plan,
        b: &BindingsRow,
        ord: u16,
        v: &Value,
        turn: &mut Turn<'_>,
        site: SlotId,
        journal: Option<(&mut Vec<String>, u32)>,
    ) -> Result<(), CoreFault> {
        let text = v.as_str().unwrap_or("");
        let kind = match v {
            Value::Option(None) => 0,
            Value::Number(_) => 1,
            _ if v.as_str().is_some() => 2,
            _ => 3,
        };
        let mut data = [0; 7];
        let mut write = [0; 6];
        let mut status = 0;
        loop {
            match k::cp_paint_publish_inline_translate(
                ord.into(),
                kind,
                text.as_bytes(),
                status,
                &data,
                journal.is_some(),
                &mut write,
            )
            .unwrap()
            {
                0 => break,
                3 => {
                    if let Some((px, pct, z)) = v
                        .as_str()
                        .and_then(crate::computed::parse_translate_parts_open)
                    {
                        data[..5]
                            .copy_from_slice(&[px[0], px[1], pct[0], pct[1], z].map(f32::to_bits));
                        status = 1;
                    } else if let Some(decl) = (self.parse.ok_or(CoreFault::InvalidPlan)?)(p, b, v)
                    {
                        data = self.dynamic.borrow_mut().views.encode(&decl);
                        status = 2;
                    } else {
                        status = 3;
                    }
                }
                _ => return Err(CoreFault::InvalidPlan),
            }
        }
        if write[5] != 0 {
            let (lines, view) = journal.unwrap();
            let mut buf = [0; 47];
            let n = k::cp_paint_translate_warning(view, &mut buf).unwrap();
            assert_ne!(n, 0);
            lines.push(String::from_utf8(buf[..n as usize].to_vec()).unwrap());
        }
        apply_write(turn, site, write)
    }
}
fn apply_write(turn: &mut Turn<'_>, site: SlotId, w: [u32; 6]) -> Result<(), CoreFault> {
    let id = w[0] as u16;
    match (w[1], w[2]) {
        (1, 0) => turn.set_style_choice(site, id, w[3]),
        (2, 0) => turn.set_style_choice_pair(site, id, [w[3], w[4]]),
        (1, 1) => turn.clear_style_choice(site, id),
        (2, 1) => turn.clear_style_choice_pair(site, id),
        _ => Err(CoreFault::InvalidPlan),
    }
}
fn publish(
    turn: &mut Turn<'_>,
    site: SlotId,
    ord: u16,
    index: Option<u32>,
) -> Result<(), CoreFault> {
    let mut write = [0; 6];
    if k::cp_paint_publish_host_style(true, ord.into(), index.unwrap_or(NONE), &mut write).unwrap()
        != 0
    {
        return Err(CoreFault::InvalidPlan);
    }
    apply_write(turn, site, write)
}
struct Bound {
    keys: Option<Vec<u32>>,
    pool: TextPool,
    binding: BindingsRow,
}
impl crate::BoundStyle for Bound {
    fn publish(
        &self,
        p: &Plan,
        paint: Option<&PaintRows>,
        turn: &mut Turn<'_>,
        site: SlotId,
        field: Field,
        v: &Value,
        journal: &mut Vec<String>,
        view: u32,
    ) -> Result<(), CoreFault> {
        let ord = if let Field::HostStyle(id) = field {
            id
        } else {
            0
        };
        match k::cp_paint_dispatch(
            matches!(field, Field::HostStyle(_)),
            self.keys.is_some(),
            paint.is_some(),
            ord.into(),
        )
        .unwrap()
        {
            1 => {
                let [kind, lo, hi] = match v.as_str() {
                    Some(s) => [2, self.pool.find(s), 0],
                    None => key(&mut TextPool::default(), v),
                };
                let idx =
                    k::cp_paint_choice_index(self.keys.as_ref().unwrap(), kind, lo, hi).unwrap();
                publish(turn, site, ord, Some(idx))
            }
            2 => publish(
                turn,
                site,
                ord,
                paint.unwrap().intern_binding(p, &self.binding, v),
            ),
            3 => paint
                .unwrap()
                .inline(p, &self.binding, ord, v, turn, site, Some((journal, view))),
            _ => Err(CoreFault::InvalidPlan),
        }
    }
}
fn bind_mode<const ROWS: u32>(
    p: &Plan,
    b: &BindingsRow,
    parse: StyleLink,
    dynamic: bool,
) -> Option<Box<dyn crate::BoundStyle>> {
    let mut pool = TextPool::default();
    let keys = choices::<ROWS>(
        p,
        b,
        parse,
        &mut pool,
        &mut Payloads::new(0),
        &mut Vec::new(),
    );
    let guarded = !dynamic
        || (keys.is_none() && crate::code::guarded_values::<ROWS>(p, b, |_| Some(())).is_some());
    let mode = k::cp_paint_bind_dynamic(
        keys.is_some(),
        guarded,
        !guarded && keys.is_none() && supported(b),
    )
    .unwrap();
    (mode != 0).then(|| {
        Box::new(Bound {
            keys,
            pool,
            binding: *b,
        }) as _
    })
}
fn bind<const ROWS: u32>(
    p: &Plan,
    b: &BindingsRow,
    parse: StyleLink,
) -> Option<Box<dyn crate::BoundStyle>> {
    bind_mode::<ROWS>(p, b, parse, false)
}
fn bind_dynamic<const ROWS: u32>(
    p: &Plan,
    b: &BindingsRow,
    parse: StyleLink,
) -> Option<Box<dyn crate::BoundStyle>> {
    bind_mode::<ROWS>(p, b, parse, true)
}

impl<'a> Reader<'a> {
    pub fn list_generation(&self, id: SlotId) -> Option<u32> {
        let generation = self.windows.and_then(|w| w.generation(self.core, id));
        let cells = [
            id.slot,
            id.generation,
            generation.is_some() as u32,
            generation.unwrap_or_default(),
            0,
            0,
        ];
        let r = k::cp_reader_list_generation(
            &cells,
            (u64::from(id.generation) << 32) | u64::from(id.slot),
        )
        .unwrap();
        (r >> 32 != 0).then_some(r as u32)
    }
    pub fn list_total_count(&self, id: SlotId) -> Option<u32> {
        let count = self.windows.and_then(|w| w.total_count(id));
        let cells = [
            id.slot,
            id.generation,
            0,
            0,
            count.is_some() as u32,
            count.unwrap_or_default(),
        ];
        let r = k::cp_reader_list_total_count(
            &cells,
            (u64::from(id.generation) << 32) | u64::from(id.slot),
        )
        .unwrap();
        (r >> 32 != 0).then_some(r as u32)
    }
    pub fn paint(
        &self,
        declaration: u32,
        row: &TextNode,
        size: [f32; 2],
    ) -> Option<PaintInputs<'a>> {
        let t = self.paint?;
        let span = k::cp_paint_rows(&t.rows, declaration).unwrap();
        let mut properties = Vec::new();
        for i in 0..(span >> 32) as u32 {
            let req = k::cp_paint_property_request(&t.rows, span as u32 - 1 + i).unwrap();
            let id = req as u16;
            match req >> 32 {
                1 => {
                    if let Some(x) = row.properties.style_choice(id) {
                        properties.extend([id.into(), 1, x, 0]);
                    }
                }
                2 => {
                    if let Some([x, y]) = row.properties.style_choice_pair(id) {
                        properties.extend([id.into(), 2, x, y]);
                    }
                }
                _ => {}
            }
        }
        let dynamic = t.dynamic.borrow();
        let mut dst = [0; 144];
        let mut work = [0];
        let font = row.layout.map_or(16., |l| l.text.size(l.font_size));
        let code = k::cp_reader_paint(
            &t.rows,
            &t.ops,
            &t.ids,
            &dynamic.store,
            &properties,
            declaration,
            size[0].to_bits(),
            size[1].to_bits(),
            font.to_bits(),
            &mut dst,
            &mut work,
        )
        .unwrap();
        self.core
            .table_work()
            .count(|c| c.entries_compared += work[0]);
        if code == 4 {
            return None;
        }
        assert_eq!(code, 0);
        let mut out = PaintInputs::default();
        for (i, &id) in dst[..6].iter().enumerate() {
            if id == NONE {
                continue;
            }
            let pool = if id < dynamic.views.first {
                &t.views
            } else {
                &dynamic.views
            };
            match i {
                0 => {
                    if let Declaration::Shadows(s) = t.views.view(4, id) {
                        (s.read)(s, &mut out);
                    }
                }
                1 => {
                    if let Declaration::Shadows(s) = pool.view(4, id) {
                        out.owned_shadows = Some(s.clone());
                    }
                }
                2 => {
                    if let Declaration::KeyframeAnims(a) = t.views.view(7, id) {
                        (a.read)(a, &mut out);
                    }
                }
                3 => {
                    if let Declaration::KeyframeAnims(a) = pool.view(7, id) {
                        out.owned_enter_anims = Some(a.clone());
                    }
                }
                4 => {
                    if let Declaration::KeyframeAnims(a) = t.views.view(7, id) {
                        (a.read)(a, &mut out);
                    }
                }
                5 => {
                    if let Declaration::KeyframeAnims(a) = pool.view(7, id) {
                        out.owned_exit_anims = Some(a.clone());
                    }
                }
                _ => unreachable!(),
            }
        }
        for (slot, cell) in dst[6..].chunks_exact(3).enumerate() {
            let [tag, x, y] = [cell[0], cell[1], cell[2]];
            if tag == 0 {
                continue;
            }
            if slot == 3 || slot == 6 {
                let pool = if x < dynamic.views.first {
                    &t.views
                } else {
                    &dynamic.views
                };
                match pool.view(if slot == 3 { 3 } else { 5 }, x) {
                    Declaration::Palette(p) => out.symbol_palette = Some(p.clone()),
                    Declaration::Gradient(g) => out.gradient = g.clone(),
                    _ => unreachable!(),
                }
            } else {
                project(&mut out, [slot as u32, tag, x, y]);
            }
        }
        Some(out)
    }
}
