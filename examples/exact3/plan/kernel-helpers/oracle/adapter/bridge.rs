use crate::{k, pack};
use exact_kernel_style::Icon;
use exact_plan::{IconsRow, Plan};

pub fn icon_of<'a>(plan: &'a Plan, row: &IconsRow) -> Option<Icon<'a>> {
    let [_, sf, view, path, svg] = pack::icon_of(row);
    let string = |id: u32| plan.strings.get(id as usize).unwrap_or("");
    let path = string(path);
    let tag = k::kh_icon_of(path.as_bytes()).unwrap();
    (tag != 0).then(|| Icon {
        sf: string(sf),
        view_box: string(view),
        path: &path[if tag == 2 { 8 } else { 0 }..],
        svg: string(svg),
        even_odd: tag == 2,
    })
}
pub fn icon_source(p: &Plan, id: PropId, v: PropValue) -> PropValue {
    let Some(s) = v.as_str() else { return v };
    let data = pack::plan(p, &[]);
    let mut dst = vec![0; data.len() * 4 + s.len() + 24];
    let n = k::kh_icon_source(&data, id as u32, s.as_bytes(), &mut dst).unwrap();
    PropValue::Str(crate::text(dst, n).into())
}
fn pins(p: &Plan, base: u32, data: &[u8], pairs: bool) -> Option<u32> {
    let v = k::kh_window_with(
        &pack::plan(p, &[]),
        base,
        data,
        pairs,
        &mut vec![0; p.axes.len() * 2],
    )
    .unwrap();
    if v >> 32 == 2 {
        crate::overflowed();
    }
    (v >> 32 != 0).then_some(v as u32)
}
pub fn window_with(p: &Plan, base: u32, pairs: &[(&str, &str)]) -> Option<u32> {
    let mut w = pack::Wire::default();
    for (name, value) in pairs {
        w.blob(name.as_bytes());
        w.blob(value.as_bytes());
    }
    pins(p, base, &w.0, true)
}
pub fn pinned(p: &Plan, text: &str, base: u32) -> Option<u32> {
    pins(p, base, text.as_bytes(), false)
}
pub fn tuples(p: &Plan) -> u32 {
    let result = k::kh_tuples(&pack::plan(p, &[])).unwrap();
    if result >> 32 != 0 {
        crate::overflowed();
    }
    result as u32
}
pub fn tuple() -> u32 {
    TUPLE.with(|t| k::kh_tuple(&[t.get()]).unwrap())
}
pub fn set_tuple(value: u32) -> u32 {
    TUPLE.with(|t| {
        let mut row = [t.get()];
        let old = k::kh_set_tuple(&mut row, value).unwrap();
        t.set(row[0]);
        old
    })
}
#[derive(Debug, Default, Clone)]
pub struct RuntimeFonts {
    rows: Vec<u32>,
    bytes: Vec<u8>,
    names: Vec<String>,
}
impl RuntimeFonts {
    pub fn intern(&mut self, name: &str, compiled: usize) -> Option<u16> {
        let n = self.names.len();
        self.rows.resize(3 + 2 * n, 0);
        let old = self.bytes.len();
        self.bytes.resize(old + name.len(), 0);
        let id = k::kh_intern(
            &mut self.rows,
            &mut self.bytes,
            name.as_bytes(),
            compiled as u64,
        )
        .unwrap();
        assert_ne!(id, u32::MAX - 1);
        if self.rows[0] as usize > n {
            self.names
                .push(std::str::from_utf8(&self.bytes[old..]).unwrap().into());
        } else {
            self.bytes.truncate(old);
        }
        id.try_into().ok()
    }
    pub fn names(&self) -> &[String] {
        &self.names
    }
    pub fn truncate(&mut self, n: usize) {
        if self.rows.is_empty() {
            self.rows.push(0)
        }
        let used = k::kh_truncate(&mut self.rows, n.try_into().unwrap()).unwrap();
        assert_ne!(used, u32::MAX);
        self.bytes.truncate(used as usize);
        self.names.truncate(self.rows[0] as usize);
    }
    pub fn interned(&self) -> Vec<(String, u16)> {
        let mut order = vec![0; self.names.len()];
        let rows = if self.rows.is_empty() {
            &[0][..]
        } else {
            &self.rows
        };
        k::kh_interned(rows, &self.bytes, &mut order).unwrap();
        order
            .iter()
            .map(|&i| {
                (
                    self.names[i as usize].clone(),
                    rows[2 * i as usize + 2].try_into().unwrap(),
                )
            })
            .collect()
    }
}
pub fn runtime_family_members(list: &str) -> Vec<RuntimeFamilyMember> {
    let mut spans = [0; 192];
    let len = k::kh_runtime_family_members(list.as_bytes(), &mut spans).unwrap();
    spans[..3 * len as usize]
        .chunks_exact(3)
        .map(|v| RuntimeFamilyMember {
            name: list[v[0] as usize..v[1] as usize].into(),
            quoted: v[2] != 0,
        })
        .collect()
}
pub fn plan_stack(p: &Plan, s: &str) -> Option<u16> {
    k::kh_plan_stack(&pack::plan(p, &[]), s.as_bytes())
        .unwrap()
        .try_into()
        .ok()
}
pub fn names_font_token(p: &Plan, s: &str) -> bool {
    k::kh_names_font_token(&pack::plan(p, &[]), s.as_bytes(), false).unwrap()
}
pub fn inherited_varying(
    p: &Plan,
    b: &exact_plan::BindingsRow,
    value: &Value,
    node: exact_plan::NodesId,
) -> Result<(), BridgeError> {
    if let Some(t) = value.as_str() {
        if k::kh_inherited_varying(
            &pack::plan(p, &[]),
            t.as_bytes(),
            b.id.into(),
            b.kind as u32,
            node.0,
        )
        .unwrap()
        {
            return Err(BridgeError::StyleKind {
                style: StyleId::from_bit(b.id.into()).unwrap(),
                value: value.clone(),
            });
        }
    }
    Ok(())
}
pub fn family_binding<'v>(
    p: &Plan,
    fonts: Option<&std::cell::RefCell<RuntimeFonts>>,
    b: &exact_plan::BindingsRow,
    value: &'v Value,
) -> (&'v Value, Option<u16>) {
    let mut w = pack::Wire::default();
    w.value(value);
    let r = k::kh_family_binding(&pack::plan(p, &[]), &w.0, b.id.into()).unwrap();
    let v = if r & 1 != 0 {
        let Value::Option(Some(inner)) = value else {
            unreachable!()
        };
        inner.as_ref()
    } else {
        value
    };
    (
        v,
        if r & 2 != 0 {
            fonts.and_then(|f| f.borrow_mut().intern(v.as_str().unwrap(), p.stacks.len()))
        } else {
            None
        },
    )
}
pub fn prop_value(id: u16, value: &Value) -> Result<(PropId, PropValue), BridgeError> {
    let mut w = pack::Wire::default();
    w.value(value);
    let mut dst = vec![0; 64 + w.0.len() * 32];
    let result = k::kh_prop_value(id.into(), &w.0, &mut dst).unwrap();
    let n = result as u32;
    if result >> 32 == 1 {
        return Err(BridgeError::UnknownProp(id));
    }
    let prop = PropId::from_wire(id).unwrap();
    let out = match result >> 32 {
        2 => {
            let mut inner = value;
            for _ in 0..n / 8 {
                let Value::Option(Some(x)) = inner else {
                    unreachable!()
                };
                inner = x;
            }
            return Err(BridgeError::PropKind {
                prop,
                value: inner.clone(),
            });
        }
        3 => return Err(BridgeError::Unset(prop)),
        4 => PropValue::Str(crate::text(dst, n).into()),
        5 => PropValue::Bool(n != 0),
        6 => PropValue::Int(i64::from_le_bytes(dst[..8].try_into().unwrap())),
        7 => PropValue::Float(f64::from_le_bytes(dst[..8].try_into().unwrap())),
        _ => panic!("insufficient prop buffer"),
    };
    Ok((prop, out))
}
use exact_kernel_style::style::{metrics, theme};
pub fn unsets(id: u16, value: &Value) -> bool {
    value
        .as_str()
        .is_some_and(|s| k::kh_unsets(id.into(), s.as_bytes(), metrics::column() as u32).unwrap())
}
pub fn set_style(
    patch: &mut StyleProps,
    id: u16,
    value: &Value,
    stacks: usize,
) -> Result<StyleId, BridgeError> {
    let mut w = pack::Wire::default();
    w.value(value);
    let s = value.as_str().unwrap_or("");
    let mut payload = [0];
    let code = k::kh_set_style(
        id.into(),
        &w.0,
        metrics::column() as u32,
        stacks as u64,
        StyleProps::default().font_family.into(),
        theme::names(s.trim()),
        &mut payload,
    )
    .unwrap();
    if code == 0 {
        return Err(BridgeError::UnknownStyle(id));
    }
    let style = StyleId::from_bit(id.into()).unwrap();
    let mismatch = || BridgeError::StyleKind {
        style,
        value: value.clone(),
    };
    let raw = payload[0];
    let v = match code {
        1 => return Err(mismatch()),
        2 => {
            return Err(BridgeError::FontStack {
                index: raw as u32,
                stacks,
            });
        }
        3 => StyleValue::Number(f64::from_bits(raw)),
        4 => StyleValue::Text(s.into()),
        5 => StyleValue::Auto,
        6 => StyleValue::Percent(f64::from_bits(raw)),
        7 => {
            patch.clear(exact_kernel_style::StyleMask::of(style));
            return Ok(style);
        }
        8 => StyleValue::Text(s[(raw >> 32) as usize..raw as u32 as usize].into()),
        _ => unreachable!(),
    };
    patch.set_dynamic(style, &v).map_err(|e| {
        if code == 8 {
            mismatch()
        } else {
            BridgeError::Style(e)
        }
    })?;
    Ok(style)
}
fn plan_write(
    patch: &mut StyleProps,
    id: u16,
    v: &Value,
    p: &Plan,
    written: bool,
) -> Result<StyleId, BridgeError> {
    let mut w = pack::Wire::default();
    w.value(v);
    let flags = k::kh_set_plan_style(
        &pack::plan(p, &[]),
        &w.0,
        id.into(),
        tuple(),
        pack::word(p.profiles.len()),
        written,
        &mut vec![0; p.axes.len() * 2],
    )
    .unwrap();
    if flags & 16 != 0 {
        crate::overflowed();
    }
    if flags == 8 {
        return Err(BridgeError::UnknownStyle(id));
    }
    if flags == 9 {
        return Err(BridgeError::StyleKind {
            style: StyleId::from_bit(id.into()).unwrap(),
            value: v.clone(),
        });
    }
    let _scope = (flags & 1 != 0).then(|| {
        exact_kernel_style::style::profiled::declarations(
            p.profiles
                .iter()
                .map(|r| (p.str(r.name), p.str(r.src), p.str(r.intent))),
        )
    });
    let _theme = (flags & 2 != 0).then(|| theme::bind(&theme_table(p)));
    let pin = Value::Number((flags >> 32) as f64);
    set_style(
        patch,
        id,
        if flags & 4 != 0 { &pin } else { v },
        p.stacks.len(),
    )
}
pub fn set_plan_style(
    patch: &mut StyleProps,
    id: u16,
    v: &Value,
    p: &Plan,
) -> Result<StyleId, BridgeError> {
    plan_write(patch, id, v, p, false)
}
fn commit_written(patch: &mut StyleProps, b: &exact_plan::BindingsRow, id: StyleId) {
    let mask = k::kh_written(
        if patch.written.has(id) { u64::MAX } else { 0 },
        id as u32,
        b.written,
    )
    .unwrap();
    if mask & (1 << (id as u32 % 64)) != 0 {
        patch.written.set(id)
    } else {
        patch.written.clear(id)
    }
}
pub fn set_binding_style(
    patch: &mut StyleProps,
    b: &exact_plan::BindingsRow,
    v: &Value,
    p: &Plan,
) -> Result<StyleId, BridgeError> {
    let id = plan_write(patch, b.id, v, p, b.written)?;
    commit_written(patch, b, id);
    Ok(id)
}
pub fn set_runtime_font_style(
    patch: &mut StyleProps,
    b: &exact_plan::BindingsRow,
    index: u16,
    stacks: usize,
) -> Result<StyleId, BridgeError> {
    let id = set_style(patch, b.id, &Value::Number(index.into()), stacks)?;
    commit_written(patch, b, id);
    Ok(id)
}
#[derive(Default)]
struct Tables {
    edits: Vec<u8>,
    owner: Vec<u8>,
    slots: Vec<u32>,
    tables: Vec<theme::Table>,
}
thread_local! {
    static THEME_TABLE:std::cell::RefCell<Tables>=Default::default();
    static TUPLE:std::cell::Cell<u32>=const{std::cell::Cell::new(0)};
}
fn plan_key(p: &Plan) -> Vec<u8> {
    [
        p.theme.as_ptr() as usize,
        p.theme.len(),
        p.strings.identity(),
    ]
    .into_iter()
    .flat_map(|x| (x as u64).to_le_bytes())
    .collect()
}
fn revise(p: &Plan, token: &[u8]) -> bool {
    THEME_TABLE.with(|state| {
        let mut state = state.borrow_mut();
        let mut out = vec![0; state.edits.len() + token.len() + 24];
        let r = k::kh_edit_token(
            &pack::plan(p, &[]),
            &plan_key(p),
            &state.edits,
            token,
            &mut out,
        )
        .unwrap();
        assert_ne!(r as u32, u32::MAX);
        out.truncate(r as u32 as usize);
        state.edits = out;
        state.owner.clear();
        state.tables.clear();
        state.slots.clear();
        r >> 32 != 0
    })
}
pub fn edit_token(p: &Plan, name: &str, value: &str, slices: &[&str]) -> bool {
    let mut w = pack::Wire::default();
    w.blob(name.as_bytes());
    w.blob(value.as_bytes());
    w.words(&[pack::word(slices.len())]);
    for s in slices {
        w.blob(s.as_bytes());
    }
    revise(p, &w.0)
}
pub fn theme_table(p: &Plan) -> theme::Table {
    theme_table_at(p, tuple())
}
pub fn theme_table_at(p: &Plan, tuple: u32) -> theme::Table {
    THEME_TABLE.with(|state| {
        let mut state = state.borrow_mut();
        let key = plan_key(p);
        match k::kh_theme_cache(&key, &state.owner, &state.slots, tuple).unwrap() {
            0 => {
                state.owner = key.clone();
                state.tables.clear();
                state.slots.clear();
            }
            1 => {}
            slot => return state.tables[(slot - 2) as usize].clone(),
        }
        let plan = pack::plan(p, &[]);
        let mut entries = vec![];
        let mut dst = vec![0; state.edits.len() + plan.len() + 16];
        for (i, row) in p.theme.iter().enumerate() {
            let r = k::kh_theme_entry(&plan, &key, &state.edits, pack::word(i), tuple, &mut dst)
                .unwrap();
            let flags = r >> 32;
            if flags == 0 {
                continue;
            }
            let text = std::str::from_utf8(&dst[..r as u32 as usize]).unwrap();
            let kind = theme::Kind::of(row.kind).unwrap();
            entries.push((
                p.str(row.name),
                text.to_string(),
                false,
                kind,
                flags & 4 != 0,
            ));
            if flags & 2 != 0 {
                entries.push((
                    p.str(row.role),
                    text.to_string(),
                    true,
                    kind,
                    flags & 4 != 0,
                ));
            }
        }
        let table = theme::kinded(
            entries
                .iter()
                .map(|(n, v, r, k, b)| (*n, v.as_str(), *r, *k, *b)),
        );
        state.tables.push(table.clone());
        state.slots.push(tuple);
        table
    })
}
pub fn role_colour(s: &str) -> Option<exact_kernel_style::ColorValue> {
    crate::decorations::contextual(s, true)
}
pub fn role_overrides(p: &Plan) -> Vec<(u8, exact_kernel_style::ColorValue)> {
    revise(p, &[]);
    let _scope = exact_kernel_style::style::profiled::declarations(
        p.profiles
            .iter()
            .map(|r| (p.str(r.name), p.str(r.src), p.str(r.intent))),
    );
    p.theme
        .iter()
        .filter_map(|row| {
            let id = k::kh_role_id(p.str(row.role).as_bytes())
                .unwrap()
                .try_into()
                .ok()?;
            Some((id, role_colour(p.str(row.value))?))
        })
        .collect()
}
pub fn set_role_overrides(p: &Plan) -> std::rc::Rc<exact_kernel_style::style::roles::Roles> {
    use exact_kernel_style::style::roles;
    let table = roles::Roles::new(role_overrides(p));
    roles::install(&table);
    table
}
#[derive(Debug, Default)]
pub struct KeyframesTable {
    rules: Vec<u8>,
    state: std::cell::RefCell<Vec<u8>>,
    parsed: Vec<std::cell::OnceCell<exact_motion::Keyframes>>,
}
pub type KeyframesLink = Option<fn(&KeyframesTable, &mut exact_motion::Animations) -> Vec<String>>;
pub fn keyframes(p: &Plan) -> KeyframesTable {
    let plan = pack::plan(p, &[]);
    let mut rules = vec![
        0;
        p.keyframes
            .iter()
            .map(|r| 8 + p.str(r.name).len() + p.str(r.css).len())
            .sum()
    ];
    let n = k::kh_keyframes(&plan, &mut rules).unwrap();
    assert_eq!(n as usize, rules.len());
    KeyframesTable {
        rules,
        state: std::cell::RefCell::new(vec![0; p.keyframes.len()]),
        parsed: (0..p.keyframes.len()).map(|_| Default::default()).collect(),
    }
}
impl KeyframesTable {
    pub fn resolve(&self, row: &mut exact_motion::Animations) -> Vec<String> {
        let mut journal = vec![];
        let mut state = self.state.borrow_mut();
        row.0.retain_mut(|a| {
            let mut dst = vec![0; self.rules.len() + a.name.len() + 64];
            let (mut done, mut parsed) = (u32::MAX, 0);
            loop {
                let r = k::kh_resolve(
                    &self.rules,
                    a.name.as_bytes(),
                    &mut state,
                    done,
                    parsed,
                    &mut dst,
                )
                .unwrap();
                assert_ne!(r, u64::MAX);
                let id = r as u32 as usize;
                if r >> 63 == 1 {
                    let text =
                        std::str::from_utf8(&dst[..((r >> 32) as usize) & 0x7fffffff]).unwrap();
                    done = pack::word(id);
                    parsed = match crate::frames::parse(text) {
                        Some(rule) => {
                            self.parsed[id].set(rule).unwrap();
                            1
                        }
                        None => 2,
                    };
                } else if r >> 32 == 1 {
                    a.keyframes = self.parsed[id].get().unwrap().clone();
                    return true;
                } else {
                    journal.push(crate::text(dst, r as u32));
                    return false;
                }
            }
        });
        journal
    }
}
pub fn atom_face_paint(
    p: &Plan,
    prop: PropId,
    value: PropValue,
    refused: &mut Vec<String>,
) -> PropValue {
    let (PropId::AtomFaces, PropValue::Str(s)) = (prop, &value) else {
        return value;
    };
    let text = s.as_str().as_bytes();
    let plan = pack::plan(p, &[]);
    let mut dst = vec![0; 16 * text.len() + 64];
    let mut d = vec![0; 6 * text.len() + 64];
    let mut j = vec![0; 12 * (text.len() + 2)];
    let mut bad = vec![0; 2 * text.len() + 16];
    let _profiles = exact_kernel_style::style::profiled::declarations(std::iter::empty());
    let mut mode = u32::from(theme::bound());
    let mut reply = String::new();
    let r = THEME_TABLE.with(|state| {
        let state = state.borrow();
        let mut buf = vec![0; text.len() + plan.len() + state.edits.len() + 32];
        loop {
            let code = k::kh_atom_face_paint(
                &plan,
                &plan_key(p),
                &state.edits,
                text,
                reply.as_bytes(),
                tuple(),
                exact_kernel_style::style::roles::column() as u32,
                mode,
                &mut j,
                &mut d,
                &mut buf,
                &mut bad,
                &mut dst,
            )
            .unwrap();
            assert_ne!(code as u32, u32::MAX);
            if code >> 63 == 0 {
                break code;
            }
            mode |= 2;
            reply.clear();
            let input = std::str::from_utf8(&buf[..code as u32 as usize]).unwrap();
            if let Some(color) =
                crate::decorations::intern_color((code >> 32) as u32 & 0x7fff_ffff, input)
            {
                use exact_kernel_style::gradient::{ColorText, color_text};
                color_text(&mut reply, color, ColorText::Wire);
                d.resize(d.len() + reply.len(), 0);
                dst.resize(dst.len() + 6 * reply.len(), 0);
            }
        }
    });
    let mut reader = crate::Read(&bad[..(r >> 32) as usize]);
    while !reader.0.is_empty() {
        refused.push(reader.string());
    }
    PropValue::Str(crate::text(dst, r as u32).into())
}
