//! Authored fields retained with one node, adapted over the K port in
//! examples/exact3/engine/core/fields/. The record is K bytes: K builds every update,
//! decides when a write changes nothing, answers every reader and encodes the wire.
//! The adapter keeps the session's shared text handles a reader lends, and calls the
//! session and style owners a K publication plan names.
use super::{columns, CoreFault, Handle, Pool, Text};
use alloc::{boxed::Box, rc::Rc, vec::Vec};
#[path = "scene_delta_styles.rs"]
mod styles;
pub(crate) use styles::{Choice, ChoicePair, ClearChoice, ClearChoicePair, Part, Retained};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum StringProperty {
    TestId,
    SemanticTag,
    NavigationKey,
    NavigationBack,
    Label,
    Value,
    RoleTokens,
    NavigationBar,
    NavigationScroll,
    Id,
    ImageSource,
    Href,
    Placeholder,
}

/// A node's K record and the shared text handles of its strings.
#[derive(Clone, Default, Debug)]
pub(crate) struct Fields {
    k: Box<[u8]>,
    strings: [Option<Text>; 13],
}
impl PartialEq for Fields {
    fn eq(&self, other: &Self) -> bool {
        core_k::core_fields_equal(&self.k, &other.k).unwrap()
    }
}
impl Eq for Fields {}

fn k_some(word: u64) -> Option<u32> {
    (word >> 32 != 0).then_some(word as u32)
}

#[derive(Clone, Default)]
pub struct Properties(Option<Handle<Retained>>);
impl Properties {
    pub(super) fn present(&self) -> bool {
        self.0.is_some()
    }
    pub fn role(&self) -> Option<u32> {
        self.0.as_ref()?.read(|f| k_some(core_k::core_fields_word(&f.k, 0).unwrap()))
    }
    pub fn heading_level(&self) -> Option<u32> {
        self.0.as_ref()?.read(|f| k_some(core_k::core_fields_word(&f.k, 1).unwrap()))
    }
    pub fn navigation_mode(text: &str) -> Result<u32, CoreFault> {
        match core_k::core_fields_navigation_mode(text.as_bytes()).unwrap() {
            3 => Err(CoreFault::TypeMismatch),
            mode => Ok(mode),
        }
    }
    pub fn owned(&self, field: StringProperty) -> Result<Option<alloc::string::String>, CoreFault> {
        self.string(field).map(|t| t.try_string()).transpose()
    }
    pub fn string(&self, field: StringProperty) -> Option<Text> {
        self.0.as_ref()?.read(|f| {
            let span = core_k::core_fields_string(&f.k, field as u32).unwrap();
            (span != u64::MAX).then(|| f.strings[field as usize].clone().expect("K holds a string"))
        })
    }
    pub fn style_choice(&self, field: u16) -> Option<u32> {
        self.0.as_ref()?.read(|f| f.choice(field))
    }
    pub fn style_choice_pair(&self, field: u16) -> Option<[u32; 2]> {
        self.0.as_ref()?.read(|f| f.choice_pair(field))
    }
    pub fn carried(&self) -> Option<Rc<dyn columns::Set>> {
        self.0.as_ref()?.read(columns::held)
    }
    pub fn flag(&self, column: u16) -> Option<bool> {
        self.0.as_ref()?.read(|f| {
            let span = core_k::core_fields_columns(&f.k).unwrap();
            if span == u64::MAX {
                return None;
            }
            let set = &f.k[span as u32 as usize..][..(span >> 32) as usize];
            match core_k::core_columns_flag(set, column.into()).unwrap() {
                2 => None,
                b => Some(b != 0),
            }
        })
    }
    pub(super) fn bytes(&self) -> usize {
        self.0.as_ref().map_or(0, |h| {
            h.read(|f| core_k::core_fields_wire_size(&f.k).unwrap() as usize)
        })
    }
    pub(super) fn encode(&self, bytes: &mut Vec<u8>) {
        if let Some(record) = &self.0 {
            record.read(|f| {
                let n = core_k::core_fields_wire_size(&f.k).unwrap() as usize;
                let at = bytes.len();
                bytes.resize(at + n, 0);
                let wrote = core_k::core_fields_encode(&f.k, &mut bytes[at..]).unwrap();
                assert_eq!(wrote as usize, n);
            });
        }
    }
}
impl PartialEq for Properties {
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Some(a), Some(b)) => a.identical(b) || a.read(|x| b.read(|y| x == y)),
            (None, None) => true,
            _ => false,
        }
    }
}
impl Eq for Properties {}
impl core::fmt::Debug for Properties {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match &self.0 {
            Some(h) => h.read(|fields| core::fmt::Debug::fmt(fields, f)),
            None => f.write_str("{}"),
        }
    }
}
pub(crate) enum PropertyWrite {
    Role(Option<u32>),
    Heading(Option<u32>),
    String(StringProperty, Option<Text>),
    Choice(u16, u32),
    ClearChoice(u16),
    ChoicePair(u16, [u32; 2]),
    ClearChoicePair(u16),
    Section(alloc::boxed::Box<dyn Change>),
}

pub(crate) trait Change {
    fn apply(&self, record: &mut Retained) -> Result<(), CoreFault>;
    fn apply_changed(&self, record: &mut Retained) -> Result<bool, CoreFault> {
        let before = record.clone();
        self.apply(record)?;
        Ok(*record != before)
    }
    fn refused(&self) -> Option<alloc::string::String>;
    fn column(&self) -> Option<(u16, Option<&columns::Value>)> {
        None
    }
}

#[derive(Default)]
pub(crate) struct PropertyStorage {
    pool: Option<Pool<Retained>>,
}
impl PropertyStorage {
    pub(crate) fn update(
        &mut self,
        current: &Properties,
        write: &PropertyWrite,
    ) -> Result<Properties, CoreFault> {
        let mut fields = current
            .0
            .as_ref()
            .map_or_else(Retained::default, |h| h.read(Clone::clone));
        let optional = |v: &Option<u32>| (u32::from(v.is_some()), v.unwrap_or(0));
        let changed = match write {
            PropertyWrite::Role(role) => {
                let (a, b) = optional(role);
                fields.k_update(0, 0, a, b, &[])?
            }
            PropertyWrite::Heading(level) => {
                let (a, b) = optional(level);
                fields.k_update(1, 0, a, b, &[])?
            }
            PropertyWrite::String(kind, text) => {
                let changed = match text {
                    Some(t) => t.with_str(|s| fields.k_update(2, *kind as u16, 1, 0, s.as_bytes()))?,
                    None => fields.k_update(2, *kind as u16, 0, 0, &[])?,
                };
                if changed && !fields.k.is_empty() {
                    fields.strings[*kind as usize] = text.clone();
                }
                changed
            }
            PropertyWrite::Choice(field, choice) => Choice(*field, *choice).apply_changed(&mut fields)?,
            PropertyWrite::ClearChoice(field) => ClearChoice(*field).apply_changed(&mut fields)?,
            PropertyWrite::ChoicePair(field, pair) => {
                ChoicePair(*field, *pair).apply_changed(&mut fields)?
            }
            PropertyWrite::ClearChoicePair(field) => {
                ClearChoicePair(*field).apply_changed(&mut fields)?
            }
            PropertyWrite::Section(change) => change.apply_changed(&mut fields)?,
        };
        if !changed {
            return Ok(current.clone());
        }
        if fields.k.is_empty() {
            return Ok(Properties::default());
        }
        let pool = self.pool.get_or_insert_with(Pool::default);
        Ok(Properties(Some(pool.put(fields)?)))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Field {
    HostStyle(u16),
    Border {
        ordinal: u16,
        property: u8,
    },
    Text,
    Role,
    Heading,
    Style(crate::style_ir::StylePropId, bool),
    String(StringProperty),
    Column(u16, columns::Kind),
}

const _: () = assert!(core::mem::size_of::<Field>() == 4);

impl Field {
    /// The binding's K tag and its kind, property or ordinal.
    fn k_field(self) -> (u32, u32) {
        match self {
            Self::HostStyle(o) => (0, o.into()),
            Self::Border { property, .. } => (1, property.into()),
            Self::Text => (2, 0),
            Self::Role => (3, 0),
            Self::Heading => (4, 0),
            Self::Style(p, _) => (5, p.0.into()),
            Self::String(k) => (6, k as u32),
            Self::Column(c, _) => (7, c.into()),
        }
    }

    pub fn border(ordinal: u16, p: crate::style_ir::StylePropId, written: bool) -> Option<Self> {
        let bits = core_k::core_field_border(p.0.into(), written).unwrap();
        (bits != u32::MAX).then_some(Self::Border {
            ordinal,
            property: bits as u8,
        })
    }

    pub fn unsets_on_refusal(self) -> bool {
        let (tag, kind) = self.k_field();
        core_k::core_field_unsets_on_refusal(tag, kind).unwrap()
    }

    pub fn set_string(
        self,
        turn: &mut crate::Turn<'_>,
        id: crate::SlotId,
        text: &str,
        roles: &[(&str, u32)],
    ) -> Result<(), CoreFault> {
        let (tag, kind) = self.k_field();
        let plan = core_k::core_field_publish(tag, kind, 0, false).unwrap();
        k_write_text(self, turn, id, text, roles, plan & 255)
    }
}

/// The product's role tokens as K reads them: role, length, bytes.
fn k_roles(roles: &[(&str, u32)]) -> Result<Vec<u8>, CoreFault> {
    let mut table = Vec::new();
    table.try_reserve_exact(roles.iter().map(|r| 8 + r.0.len()).sum())?;
    for (token, role) in roles {
        table.extend(role.to_le_bytes());
        table.extend((token.len() as u32).to_le_bytes());
        table.extend_from_slice(token.as_bytes());
    }
    Ok(table)
}

fn k_write_text(
    field: Field,
    turn: &mut crate::Turn<'_>,
    id: crate::SlotId,
    text: &str,
    roles: &[(&str, u32)],
    first: u32,
) -> Result<(), CoreFault> {
    match (first, field) {
        (5, _) => turn.set_text(id, text),
        (6, Field::String(kind)) => turn.set_string_property(id, kind, text),
        (7, _) if core_k::core_field_blank(text.as_bytes()).unwrap() => {
            turn.clear_string_property(id, StringProperty::RoleTokens)?;
            turn.set_role(id, None)
        }
        // Keep an unknown token list so the scene reader can refuse it by its spelling.
        (7, _) => {
            let found = core_k::core_field_role(text.as_bytes(), &k_roles(roles)?).unwrap();
            assert_eq!(found >> 33, 0);
            turn.set_string_property(id, StringProperty::RoleTokens, text)?;
            turn.set_role(id, k_some(found))
        }
        _ => Err(CoreFault::TypeMismatch),
    }
}

#[derive(Clone, Copy)]
pub enum Operand<'a> {
    Text(&'a str),
    Bool(bool),
    Level(u32),
    Number(f64),
    Other,
}
impl Field {
    pub fn publish(
        self,
        turn: &mut crate::Turn<'_>,
        names: &mut crate::scene_names::Names,
        id: crate::SlotId,
        value: Option<Operand<'_>>,
        roles: &[(&str, u32)],
    ) -> Result<(), CoreFault> {
        self.publish_selected::<true>(turn, names, id, value, roles)
    }
    pub fn publish_selected<const STYLES: bool>(
        self,
        turn: &mut crate::Turn<'_>,
        names: &mut crate::scene_names::Names,
        id: crate::SlotId,
        value: Option<Operand<'_>>,
        roles: &[(&str, u32)],
    ) -> Result<(), CoreFault> {
        let (tag, kind) = self.k_field();
        let operand = match value {
            Some(Operand::Text(_)) => 0,
            Some(Operand::Bool(_)) => 1,
            Some(Operand::Level(_)) => 2,
            Some(Operand::Number(_)) => 3,
            Some(Operand::Other) => 4,
            None => 5,
        };
        let plan = core_k::core_field_publish(tag, kind, operand, STYLES).unwrap();
        let (field, edge) = match self {
            Self::Border { ordinal, property } if plan & 65536 != 0 => (
                Self::Style(
                    crate::style_ir::StylePropId(u16::from(property & 127)),
                    property & 128 != 0,
                ),
                Some(ordinal),
            ),
            field => (field, None),
        };
        // The write K chose; the session and style owners perform it.
        match (plan & 255, field, value) {
            (0, ..) => Err(CoreFault::TypeMismatch),
            (1, Self::HostStyle(ordinal), Some(value)) => {
                use crate::style_ir::literal::Literal;
                let value = match value {
                    Operand::Number(n) => Literal::Number(n),
                    Operand::Text(s) => Literal::Str(s),
                    _ => unreachable!(),
                };
                let choice = turn
                    .session
                    .declaration(id)
                    .and_then(|declaration| turn.baked?.paint(declaration, ordinal, value))
                    .ok_or(CoreFault::MalformedStyle)?;
                turn.set_style_choice(id, ordinal, choice)
            }
            (2, _, Some(Operand::Level(n))) => turn.set_heading_level(id, n),
            (3, Self::Style(property, written), Some(operand)) => {
                use crate::style_ir::{
                    literal::{self, Literal},
                    StyleOperand,
                };
                let value = match operand {
                    Operand::Number(n) => Literal::Number(n),
                    Operand::Bool(b) => Literal::Bool(b),
                    Operand::Text(s) => Literal::Str(s),
                    _ => unreachable!(),
                };
                let names = turn.session.layout.names();
                match literal::value_in(property, value, names)
                    .or_else(|| turn.baked?.get(property, written, value))
                {
                    Some(typed) => {
                        if let Some(ordinal) = edge {
                            turn.set_style_choice(
                                id,
                                ordinal,
                                typed.edge_scalar().ok_or(CoreFault::TypeMismatch)?,
                            )?;
                        }
                        turn.set_style_value(
                            id,
                            property,
                            Some(StyleOperand::binding(typed, written)),
                        )
                    }
                    None if matches!(value, Literal::Str(s) if literal::clears(s))
                        || turn
                            .baked
                            .is_some_and(|b| b.clears(property, written, value)) =>
                    {
                        if let Some(ordinal) = edge {
                            turn.set_style_choice(id, ordinal, u32::MAX)?;
                        }
                        turn.set_style_value(id, property, None)
                    }
                    None => Err(CoreFault::MalformedStyle),
                }
            }
            (4, Self::Style(property, _), None) => {
                if let Some(ordinal) = edge {
                    turn.set_style_choice(id, ordinal, u32::MAX)?;
                }
                turn.set_style_value(id, property, None)
            }
            (5 | 6 | 7, _, Some(Operand::Text(text))) => {
                k_write_text(self, turn, id, text, roles, plan & 255)
            }
            (5 | 7, _, None) => k_write_text(self, turn, id, "", roles, plan & 255),
            (8, ..) => turn.clear_heading_level(id),
            (9, Self::String(k), None) => turn.clear_string_property(id, k),
            (first, ..) => panic!("K publication plan {first} for {self:?}"),
        }?;
        match ((plan >> 8) & 255, value) {
            (1, text) => {
                turn.text_present(id, text.is_some())?;
                names.show(id, text.is_some())
            }
            (2, Some(Operand::Text(name))) => names.rename(id, Some(name.into())),
            (3, _) => names.rename(id, None),
            _ => Ok(()),
        }
    }
}

/// Authored fields interpreted on a displayed text or input node.
pub struct DisplayFields {
    pub typography: Option<Typography>,
    pub role: Option<u32>,
    pub heading: Option<(u32, f32, u32)>,
    pub label: Option<alloc::string::String>,
    pub text: Option<alloc::string::String>,
}
impl Properties {
    fn k_record<R>(&self, read: impl FnOnce(&[u8]) -> R) -> R {
        match &self.0 {
            Some(h) => h.read(|f| read(&f.k)),
            None => read(&[]),
        }
    }
}
impl super::TextNode {
    pub fn display_fields(&self, text: bool, input: bool) -> Result<DisplayFields, CoreFault> {
        let props = &self.properties;
        let heading = k_some(props.k_record(|k| core_k::core_fields_heading(k).unwrap())).map(|level| {
            (
                level,
                self.layout.map_or(16., |l| l.text.size(l.font_size)),
                self.layout
                    .filter(|l| l.text.start.weight != 0)
                    .map_or(400, |l| u32::from(l.text.start.weight)),
            )
        });
        let value = if text {
            Some(self.text.clone())
        } else if input {
            props.string(StringProperty::Value)
        } else {
            None
        };
        Ok(DisplayFields {
            typography: if text || input {
                self.typography(heading.is_some())
            } else {
                None
            },
            role: props.role(),
            heading,
            label: props.owned(StringProperty::Label)?,
            text: value
                .filter(|s| *s != "")
                .map(|s| s.try_string())
                .transpose()?,
        })
    }
    pub fn frame(&self) -> [f32; 4] {
        let [x, y, w, h, _] = self.layout.map_or([0.; 5], |l| l.points());
        [x, y, w, h]
    }
}

impl DisplayFields {
    pub fn authored_role(&self, default: u32, decorative: bool, none: u32) -> Option<u32> {
        let labelled = self.label.as_deref().is_some_and(|l| !l.is_empty());
        k_some(
            core_k::core_fields_authored_role(
                self.role.is_some(),
                self.role.unwrap_or(0),
                default,
                labelled,
                decorative,
                none,
            )
            .unwrap(),
        )
    }
}
pub struct ImageFields {
    pub kind: u32,
    pub source: alloc::string::String,
    pub tint: Option<[u32; 2]>,
}
impl super::TextNode {
    pub fn image(&self, resolve: fn(&str) -> &str) -> Result<Option<ImageFields>, CoreFault> {
        let found = self.properties.k_record(|k| core_k::core_fields_image_kind(k).unwrap());
        if found == u32::MAX {
            return Ok(None);
        }
        let Some(source) = self.properties.owned(StringProperty::ImageSource)? else {
            unreachable!("K holds an image source");
        };
        let kind = found & 255;
        let tint = (kind == 2)
            .then_some(self.layout)
            .flatten()
            .filter(|l| l.text.colour())
            .map(|l| l.text.ink(l.color, l.dark));
        let source = if kind == 2 {
            alloc::string::String::from(resolve(&source[(found >> 8) as usize..]))
        } else {
            source
        };
        Ok(Some(ImageFields { kind, source, tint }))
    }
    fn typography(&self, heading: bool) -> Option<Typography> {
        let layout = self.layout?;
        let font = layout.text.size(layout.font_size);
        let leading = layout.text.start.line_height(font);
        Some(Typography {
            font: (layout.text.font() && !heading).then_some(font),
            color: layout
                .text
                .colour()
                .then(|| layout.text.ink(layout.color, layout.dark)),
            weight: layout.text.scene_weight(heading).into(),
            own_weight: layout.text.own_weight().into(),
            alignment: layout.text.alignment(layout.direction),
            direction: if layout.text.directed() {
                layout.direction as u32 + 1
            } else {
                0
            },
            #[cfg(exact_typography)]
            baseline: f32::from_bits(layout.content_baseline),
            #[cfg(not(exact_typography))]
            baseline: layout.points()[4],
            line_height: leading.unwrap_or_default(),
            has_line_height: leading.is_some(),
            #[cfg(exact_typography)]
            face: layout.text.face,
        })
    }
    pub fn paint_position(&self) -> Option<(bool, bool)> {
        self.paint_position_with_tint(false)
    }
    pub fn paint_position_with_tint(&self, tinted_image: bool) -> Option<(bool, bool)> {
        self.paint_position_for(tinted_image, true)
    }
    #[inline]
    pub fn paint_position_for(
        &self,
        host_policy: bool,
        authored_tag: bool,
    ) -> Option<(bool, bool)> {
        let l = self.layout?;
        let bits = self.properties.k_record(|k| {
            core_k::core_fields_paint_position(
                k,
                true,
                l.parent.is_some(),
                l.sticky(),
                l.relative,
                host_policy,
                authored_tag,
            )
            .unwrap()
        });
        (bits & 1 != 0).then_some((bits & 2 != 0, bits & 4 != 0))
    }
}

