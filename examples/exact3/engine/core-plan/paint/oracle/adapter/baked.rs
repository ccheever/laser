pub fn scalar_clear(p: &Plan, word: Option<&str>) -> bool {
    word.is_some_and(|s| {
        crate::paint_ffi::cp_baked_scalar_clear(
            s.as_bytes(),
            crate::theme::any_token(p, s).is_some(),
        )
        .unwrap()
    })
}
pub fn mounts_any(p: &Plan, bindings: &BTreeSet<exact_plan::BindingsId>) -> bool {
    let span = exact_core_regions::template::interval(p);
    let mut nodes = Vec::new();
    for node in p.nodes.iter() {
        for id in node.bindings.iter() {
            nodes.extend([
                id.0,
                id.0 + 1,
                crate::regions::in_forest(p, span, node) as u32,
            ]);
        }
    }
    let ids = bindings.iter().map(|id| id.0).collect::<Vec<_>>();
    crate::paint_ffi::cp_baked_mounts_any(&nodes, &ids).unwrap()
}
pub fn needs_table(
    p: StylePropId,
    v: &exact_plan::Value,
    declaration: &crate::Declaration,
) -> bool {
    let tag = match declaration {
        crate::Declaration::Set(_) => 0,
        crate::Declaration::Clear => 1,
        _ => 2,
    };
    let names = Some(exact_core::style_ir::named::NAMED_STYLES);
    let clear = v
        .as_str()
        .is_some_and(|s| crate::paint_ffi::cp_baked_scalar_clear(s.as_bytes(), false).unwrap());
    crate::paint_ffi::cp_baked_needs_table(
        tag,
        scalar(p, v, names).is_some(),
        v.as_str().is_some(),
        clear,
    )
    .unwrap()
}

use crate::{paint_ffi as k, Declaration as D};
use exact_core::style_ir::literal::Baked;
use exact_plan::Value;
pub type Prepare = fn(&Plan, Links) -> Option<Box<dyn Baked>>;
type Names = Option<exact_core::style_ir::named::NamedStyles>;

fn tag(d: Option<&D>) -> u32 {
    match d {
        Some(D::Set(_)) => 0,
        Some(D::Clear) => 1,
        _ => 10,
    }
}
fn literal(v: &Value) -> Option<Literal<'_>> {
    match v {
        Value::Number(n) => Some(Literal::Number(*n)),
        _ => v.as_str().map(Literal::Str),
    }
}
pub(crate) fn scalar(p: StylePropId, v: &Value, names: Names) -> Option<StyleValue> {
    let kind = match v {
        Value::Number(_) => 1,
        _ if v.as_str().is_some() => 2,
        _ => 0,
    };
    if !k::cp_baked_scalar_kind(kind).unwrap() {
        return None;
    }
    exact_core::style_ir::literal::value_in(p, literal(v)?, names)
}
pub(crate) fn region_value(
    plan: &Plan,
    b: &BindingsRow,
    p: StylePropId,
    v: &Value,
    unit: Option<&crate::StyleUnit>,
) -> Option<()> {
    let plain = scalar(p, v, unit.and_then(|u| u.named)).is_some();
    let d = if plain {
        None
    } else {
        unit.and_then(|u| (u.parse)(plan, b, v))
    };
    k::cp_baked_region_value(
        tag(d.as_ref()),
        plain,
        unit.is_some(),
        unit.is_some_and(|u| u.baked.is_some()),
        v.as_str().is_some(),
        v.as_str()
            .is_some_and(|s| k::cp_baked_scalar_clear(s.as_bytes(), false).unwrap()),
    )
    .unwrap()
    .then_some(())
}

// K owns all keys and table placement. The product owns the opaque
// StyleValue records that the ABI returns by index.
#[derive(Default)]
struct Values {
    strings: Vec<u8>,
    table: Vec<u32>,
    payloads: Vec<StyleValue>,
}
impl Values {
    fn encode(&mut self, value: &Value) -> [u32; 3] {
        match literal(value) {
            Some(Literal::Number(n)) => [1, n.to_bits() as u32, (n.to_bits() >> 32) as u32],
            Some(Literal::Str(s)) => {
                self.strings
                    .resize(self.strings.len().max(4) + 4 + s.len(), 0);
                let key = k::cp_paint_text(&mut self.strings, s.as_bytes(), true).unwrap();
                assert_ne!(key, u32::MAX);
                let used = u32::from_le_bytes(self.strings[..4].try_into().unwrap()) as usize;
                self.strings.truncate(used);
                [2, key, 0]
            }
            _ => [3, 0, 0],
        }
    }
    fn row(
        &mut self,
        rows: &mut Vec<u32>,
        mut row: [u32; 14],
        raw: Option<&Value>,
        themed: Option<&Value>,
        d: Option<&D>,
    ) {
        row[3] = tag(d);
        if let Some(raw) = raw {
            row[4..7].copy_from_slice(&self.encode(raw));
        }
        if let Some(themed) = themed {
            row[7..10].copy_from_slice(&self.encode(themed));
        }
        if let Some(D::Set(v)) = d {
            row[10] = self.payloads.len().try_into().unwrap();
            self.payloads.push(*v);
        }
        rows.extend(row);
    }
    fn lookup(&self, p: StylePropId, written: bool, value: Literal<'_>, clear: bool) -> u64 {
        let (kind, lo, hi) = match value {
            Literal::Number(n) => (1, n.to_bits() as u32, (n.to_bits() >> 32) as u32),
            Literal::Str(s) => (
                2,
                k::cp_paint_text_find(&self.strings, s.as_bytes()).unwrap(),
                0,
            ),
            Literal::Bool(_) => (3, 0, 0),
        };
        k::cp_baked_get(&self.table, p.0.into(), written as u32, kind, lo, hi, clear).unwrap()
    }
}
impl Baked for Values {
    fn get(&self, p: StylePropId, w: bool, v: Literal<'_>) -> Option<StyleValue> {
        self.payloads
            .get(self.lookup(p, w, v, false) as usize)
            .copied()
    }
    fn clears(&self, p: StylePropId, w: bool, v: Literal<'_>) -> bool {
        self.lookup(p, w, v, true) == 1
    }
    fn paint(&self, _: u32, _: u16, _: Literal<'_>) -> Option<u32> {
        None
    }
}

// Each callback runs only when K requests its completion. The outer
// iteration exposes the Plan's opaque node and binding views in order.
fn collect<const SELECT: u32>(p: &Plan, links: Links, dynamic: bool) -> Option<Values> {
    let mut values = Values::default();
    let mut rows = Vec::new();
    let span = links.regions.and_then(|r| (r.interval)(p));
    for node in p.nodes.iter() {
        let forest = crate::regions::in_forest(p, span, node);
        for id in node.bindings.iter() {
            let b = p.binding(id);
            let mut row = [0u32; 14];
            row[1] = b.written as u32;
            row[11] = id.0;
            row[2] = u32::from(b.kind == BindingKind::Style)
                | ((forest as u32) << 1)
                | ((links.product.is_some() as u32) << 8)
                | ((links.styles.is_some() as u32) << 11);
            let mut prop = None;
            let mut raw = None;
            let mut themed = None;
            let mut decl = None;
            let mut forms = None;
            let mut cursor = 0;
            loop {
                cursor = k::cp_baked_request(dynamic, cursor, row[2], tag(decl.as_ref())).unwrap();
                match cursor {
                    0 => break,
                    1 => {
                        let key = crate::binding_name(&b);
                        prop = crate::support::lookup(&key)
                            .or_else(|| crate::terminal_style(&key))
                            .and_then(|r| r.style());
                        if let Some(p) = prop {
                            row[0] = p.0.into();
                            row[2] |= 4096;
                        }
                    }
                    2 => decl = translate::linked_declaration(p, &b, links),
                    3 => {
                        raw = crate::literal_value(p, &b);
                        if raw.is_none() {
                            row[2] |= 4;
                        }
                        if let (Some(D::Clear), Some(s)) =
                            (decl.as_ref(), raw.as_ref().and_then(Value::as_str))
                        {
                            row[2] |= (scalar_clear(p, Some(s)) as u32) << 5;
                        }
                    }
                    4 => {
                        if let (Some(theme), Some(v)) = (links.theme, &raw) {
                            let t = (theme.themed)(
                                p,
                                exact_core::scene_delta::Field::Style(prop?, b.written),
                                v.clone(),
                            );
                            if &t != v {
                                themed = Some(t)
                            }
                        }
                    }
                    5 => {
                        forms = crate::guarded_forms::<SELECT>(p, &b, links.styles?.parse);
                        row[2] |= (forms.is_some() as u32) << 3;
                    }
                    6 => row[2] |= (links.styles?.prepare(p, &b, false).is_some() as u32) << 9,
                    7 => row[2] |= (crate::computed::open_style_supported(prop?) as u32) << 7,
                    8 => {
                        row[2] |= (crate::code::guarded_values::<SELECT>(p, &b, |_| Some(()))
                            .is_some() as u32)
                            << 10
                    }
                    9 => {
                        values.row(&mut rows, row, raw.as_ref(), themed.as_ref(), decl.as_ref());
                        break;
                    }
                    10 => return None,
                    11 => {
                        for (v, d) in forms.take()? {
                            let mut form = row;
                            form[2] |=
                                (scalar(prop?, &v, links.styles?.named).is_some() as u32) << 4;
                            form[2] |= (v.as_str().is_some_and(|s| {
                                k::cp_baked_scalar_clear(s.as_bytes(), false).unwrap()
                            }) as u32)
                                << 5;
                            values.row(&mut rows, form, Some(&v), None, Some(&d));
                        }
                        break;
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
    values.table.resize(2 + 18 * (rows.len() / 14), 0);
    let status = match (dynamic, SELECT) {
        (false, 0) => k::cp_baked_prepare(&rows, &mut values.table),
        (false, crate::GUARD_CALLS) => k::cp_baked_prepare_guarded(&rows, &mut values.table),
        _ => k::cp_baked_prepare_with(&rows, SELECT, &mut values.table),
    }
    .unwrap();
    assert_ne!(status, 2);
    if status != 0 {
        return None;
    }
    values.table.truncate(2 + 6 * values.table[0] as usize);
    Some(values)
}
pub fn prepare(p: &Plan, links: Links) -> Option<Box<dyn Baked>> {
    prepare_with::<0>(p, links)
}
pub fn prepare_guarded(p: &Plan, links: Links) -> Option<Box<dyn Baked>> {
    prepare_with::<{ crate::GUARD_CALLS }>(p, links)
}
pub fn prepare_with<const SELECT: u32>(p: &Plan, links: Links) -> Option<Box<dyn Baked>> {
    let t = collect::<SELECT>(p, links, false)?;
    (t.table[1] != 0).then(|| Box::new(t) as Box<dyn Baked>)
}

pub(crate) struct Mounted {
    plan: PlanRef,
    paint: Option<crate::paint::PaintRows>,
    values: Option<Box<dyn Baked>>,
    mask: u32,
    parse: crate::StyleLink,
    dynamic: Vec<u32>,
}
pub(crate) trait Operands {
    fn paint(&self) -> Option<&crate::paint::PaintRows>;
    fn values(&self) -> Option<&dyn Baked>;
}
impl Operands for Mounted {
    fn paint(&self) -> Option<&crate::paint::PaintRows> {
        self.paint.as_ref()
    }
    fn values(&self) -> Option<&dyn Baked> {
        (self.mask & 14 != 0).then_some(self)
    }
}
impl Mounted {
    fn resolve(
        &self,
        p: StylePropId,
        w: bool,
        v: Literal<'_>,
        clear: bool,
        hit: Option<D>,
    ) -> Option<D> {
        let id = k::cp_baked_resolve(hit.is_some(), &self.dynamic, p.0.into(), w as u32).unwrap();
        if id >> 32 == 0 {
            return hit;
        }
        let b = self.plan.binding(exact_plan::BindingsId(id as u32));
        let input = match v {
            Literal::Bool(b) => Value::Bool(b),
            Literal::Str(s) => Value::str(s),
            Literal::Number(n) => Value::Number(n),
        };
        let d = (self.parse)(&self.plan, &b, &input);
        let result = k::cp_baked_finish(tag(d.as_ref()), 0, clear).unwrap();
        d.filter(|_| result != u32::MAX)
    }
}
impl Baked for Mounted {
    fn get(&self, p: StylePropId, w: bool, v: Literal<'_>) -> Option<StyleValue> {
        let hit = self
            .values
            .as_ref()
            .and_then(|t| t.get(p, w, v))
            .map(D::Set);
        match self.resolve(p, w, v, false, hit)? {
            D::Set(x) => Some(x),
            _ => None,
        }
    }
    fn clears(&self, p: StylePropId, w: bool, v: Literal<'_>) -> bool {
        let hit = self
            .values
            .as_ref()
            .is_some_and(|t| t.clears(p, w, v))
            .then_some(D::Clear);
        self.resolve(p, w, v, true, hit).is_some()
    }
    fn paint(&self, node: u32, ordinal: u16, value: Literal<'_>) -> Option<u32> {
        self.paint
            .as_ref()?
            .regional_choice(&self.plan, node, ordinal, value)
    }
}
pub(crate) fn mount_operands(
    p: &PlanRef,
    links: Links,
    stateful: bool,
) -> Option<Box<dyn Operands>> {
    let styles = links.styles;
    let request = k::cp_baked_mount_request(
        styles.is_some(),
        stateful,
        styles.is_some_and(|s| s.paint.is_some()),
        styles.is_some_and(|s| s.baked.is_some()),
    )
    .unwrap();
    let unit = styles?;
    let paint = if request & 1 != 0 {
        (unit.paint?.prepare)(p, unit.parse, unit.metric, links.style_column)
    } else {
        None
    };
    let values = if request & 2 != 0 {
        (unit.baked?)(p, links)
    } else {
        None
    };
    let dynamic = if request & 4 != 0 {
        collect::<0>(p, links, true)?.table
    } else {
        Vec::new()
    };
    let mask = k::cp_baked_mount_operands(
        true,
        stateful,
        paint.is_some(),
        paint.as_ref().is_some_and(|t| t.has_regional()),
        values.is_some(),
        dynamic.first().is_some_and(|&n| n > 0),
    )
    .unwrap();
    (mask != 0).then(|| {
        Box::new(Mounted {
            plan: p.clone(),
            paint,
            values,
            mask,
            parse: unit.parse,
            dynamic,
        }) as _
    })
}
#[cfg(cp_adapter)]
pub(crate) fn check_pool() {
    let mut values = Values::default();
    let word = Value::str("background");
    for _ in 0..10_000 {
        assert_eq!(values.encode(&word), [2, 4, 0]);
    }
    assert_eq!(values.strings.len(), 18);
}
