pub(crate) use crate::catalog::{
    GUARD_CALLS, LIST_SUPPORT, PLAIN_TEXT_NONE, ROOT_FONT_COMMAND, ROOT_FONT_KEY, SUPPORT,
    UNREAD_ROWS, VISIBILITY_ID, VISIBILITY_KEY,
};
use crate::{
    catalog::{KEYS, TARGET, UNREAD},
    k,
};
use exact_core::scene_delta::columns::Kind as K;
pub(super) use exact_core::scene_delta::Field;
use exact_core::scene_delta::StringProperty as S;
const STRINGS: [S; 13] = [
    S::TestId,
    S::SemanticTag,
    S::NavigationKey,
    S::NavigationBack,
    S::Label,
    S::Value,
    S::RoleTokens,
    S::NavigationBar,
    S::NavigationScroll,
    S::Id,
    S::ImageSource,
    S::Href,
    S::Placeholder,
];
const KINDS: [K; 4] = [K::Str, K::Bool, K::Int, K::Float];
const fn unpack(v: u32) -> Field {
    let id = (v >> 8) as u16;
    match v as u8 {
        0 => Field::HostStyle(id),
        1 => Field::Border {
            ordinal: id,
            property: (v >> 24) as u8,
        },
        2 => Field::Text,
        3 => Field::Role,
        4 => Field::Heading,
        5 => Field::Style(P(id), v >> 24 != 0),
        6 => Field::String(STRINGS[id as usize]),
        7 => Field::Column(id, KINDS[(v >> 24) as usize]),
        _ => panic!(),
    }
}
fn pack(f: Field) -> u32 {
    match f {
        Field::Text => 2,
        Field::Role => 3,
        Field::Heading => 4,
        Field::String(s) => 6 | ((s as u32) << 8),
        Field::Column(i, t) => 7 | ((i as u32) << 8) | ((t as u32) << 24),
        Field::HostStyle(i) => (i as u32) << 8,
        Field::Style(p, w) => 5 | ((p.0 as u32) << 8) | ((w as u32) << 24),
        Field::Border { ordinal, property } => {
            1 | ((ordinal as u32) << 8) | ((property as u32) << 24)
        }
    }
}
pub(crate) const fn decode(v: u32) -> Lower {
    let id = v >> 8;
    match v as u8 {
        0 => Lower::Metadata,
        1 => Lower::Literal,
        2 => Lower::Property(unpack(id)),
        3 => Lower::ControlType,
        4 => Lower::PlaceholderColour,
        5 => Lower::Paint(id as u16),
        6 => Lower::Node(LayoutKind::ALL[id as usize]),
        7 => Lower::Style(P(id as u16)),
        8 => Lower::Column(id as u16, KINDS[(v >> 24) as usize]),
        _ => panic!(),
    }
}
pub(crate) fn option(v: u32) -> Option<Lower> {
    (v != u32::MAX).then(|| decode(v))
}
impl Lower {
    fn encode(self) -> u32 {
        match self {
            Self::Metadata => 0,
            Self::Literal => 1,
            Self::Property(f) => 2 | (pack(f) << 8),
            Self::ControlType => 3,
            Self::PlaceholderColour => 4,
            Self::Paint(i) => 5 | ((i as u32) << 8),
            Self::Node(t) => 6 | ((t as u32) << 8),
            Self::Style(p) => 7 | ((p.0 as u32) << 8),
            Self::Column(i, t) => 8 | ((i as u32) << 8) | ((t as u32) << 24),
        }
    }
    pub(super) fn style(self) -> Option<P> {
        u16::try_from(k::cp_catalogue_lower_style(self.encode()).unwrap())
            .ok()
            .map(P)
    }
    pub(super) fn column(self) -> bool {
        k::cp_catalogue_lower_column(self.encode()).unwrap()
    }
    pub(super) fn field(self, written: bool) -> Option<Field> {
        let v = match self {
            Self::Property(f) => k::cp_catalogue_lower_property(pack(f)),
            _ => k::cp_catalogue_lower_field(self.encode(), written),
        }
        .unwrap();
        (v != u32::MAX).then(|| unpack(v))
    }
}
#[cfg(test)]
pub(crate) fn keys() -> impl Iterator<Item = &'static str> {
    let mut cursor = 0;
    std::iter::from_fn(move || {
        let i = k::cp_catalogue_key(cursor, TARGET).unwrap();
        if i == u32::MAX {
            return None;
        }
        cursor = i + 1;
        Some(if i as usize >= KEYS.len() {
            UNREAD[i as usize - KEYS.len()]
        } else {
            KEYS[i as usize]
        })
    })
}
pub(crate) fn unread_row(id: u16) -> Option<u32> {
    let b = k::cp_catalogue_unread_row(id.into()).unwrap();
    (b != 0).then_some(b)
}
pub(crate) fn unread_key<const SELECT: u32>(rows: u32, key: &str) -> bool {
    k::cp_unread_key(SELECT, rows, key.as_bytes()).unwrap()
}
pub(crate) fn unread_style<const ROWS: u32>(id: u16) -> bool {
    k::cp_catalogue_unread_style(ROWS, id.into()).unwrap()
}
pub(crate) fn carried(id: u16) -> Option<K> {
    KINDS
        .get(k::cp_catalogue_carried(id.into(), TARGET).unwrap() as usize)
        .copied()
}
pub(crate) fn named(f: Field) -> Option<&'static str> {
    let i = k::cp_catalogue_named(pack(f), TARGET).unwrap() as usize;
    KEYS.get(i).map(|s| &s[5..])
}
pub(crate) fn lookup(key: &str) -> Option<Lower> {
    option(k::cp_catalogue_lookup(key.as_bytes(), TARGET).unwrap())
}
pub(crate) fn lookup_for(key: &str, uikit: bool, host: crate::AdmissionHost) -> Option<Lower> {
    option(k::cp_lookup_for(key.as_bytes(), uikit, host as u32, TARGET).unwrap())
}
pub(crate) fn native_reader_for(id: u16, metadata: bool) -> u8 {
    k::cp_catalogue_native_reader_for(id.into(), metadata).unwrap() as u8
}
#[cfg(exact_native)]
pub(crate) fn native_reader(id: u16) -> u8 {
    k::cp_catalogue_native_reader(id.into(), TARGET).unwrap() as u8
}
