mod valued;
pub(crate) use crate::spelling::{similar_attr, similar_tag};
pub use valued::{attr_valued, rows};
pub(crate) use valued::{project, requires_authored_value};

pub(crate) fn record(label: &'static str) {
    static SEEN: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<&str>>> =
        std::sync::OnceLock::new();
    if SEEN
        .get_or_init(Default::default)
        .lock()
        .unwrap()
        .insert(label)
    {
        if let Ok(file) = std::env::var("CL_LOOKUP_TRACE") {
            std::fs::write(format!("{file}.{label}"), label).unwrap();
        }
    }
}

// Borrow static storage only after the descriptor has been selected and
// copied by the K implementation. The adapter has no spelling index.
fn descriptor(index: u32) -> Option<&'static [u8]> {
    if index == u32::MAX {
        return None;
    }
    let mut bytes = [0; 512];
    let count = cl_ffi::cl_tags_entry(index, &mut bytes).unwrap();
    let data = DESCRIPTORS[index as usize];
    assert_eq!(data, &bytes[..count as usize]);
    Some(data)
}

/// Tag projection with borrowed literal rows.
pub fn tag(name: &str) -> Option<Tag> {
    let index = cl_ffi::cl_tags_tag(name.as_bytes()).unwrap();
    record("tag");
    let data = descriptor(index)?;
    let (fixed_styles, fixed_props) = FIXED[index as usize];
    Some(Tag {
        node_type: NodeType::from_wire(data[0]).unwrap(),
        positional: PropId::from_wire(u16::from_le_bytes([data[1], data[2]])),
        fixed_styles,
        fixed_props,
    })
}

fn target(index: u32) -> Option<AttrTarget> {
    use AttrTarget::*;
    if index == u32::MAX {
        return None;
    }
    if index >= STYLE_OFFSET {
        return Some(
            crate::style_names::STYLE_NAMES[(index - STYLE_OFFSET) as usize]
                .2
                .clone(),
        );
    }
    let data = descriptor(index)?;
    let prop = || PropId::from_wire(u16::from_le_bytes([data[1], data[2]])).unwrap();
    Some(match data[0] {
        0 => Styles(STYLE_LISTS[index as usize]),
        1 => Prop(prop()),
        2 => InvertedBoolProp(prop()),
        3 => Handler(std::str::from_utf8(&data[1..]).unwrap()),
        4 => Flex,
        5 => Shorthand,
        6 => Surface,
        7 => MediaMetadata,
        8 => DataTransfer,
        _ => unreachable!(),
    })
}

/// Borrow an attribute target by its K ordinal.
pub fn attr(name: &str) -> Option<AttrTarget> {
    // Preserve the image group's lookup and its cost instrumentation.
    let hint = crate::images::hint;
    #[cfg(test)]
    let hint = crate::images::tests::lookup(crate::images::tests::Caller::Attr, hint);
    let prop = hint(name);
    let index = cl_ffi::cl_tags_attr(name.as_bytes()).unwrap();
    record("attr");
    let result = target(index);
    if let Some(id) = prop {
        assert_eq!(result, Some(AttrTarget::Prop(id)));
    }
    result
}

/// Whether an attribute sets style rows.
pub fn style(name: &str) -> bool {
    cl_ffi::cl_tags_style(name.as_bytes()).unwrap()
}

pub(crate) fn paragraph(tag: &str) -> bool {
    cl_ffi::cl_tags_paragraph(tag.as_bytes()).unwrap()
}

/// Property type in schema order.
pub fn prop_ty(prop: PropId) -> PropTy {
    [PropTy::Str, PropTy::Bool, PropTy::Int, PropTy::Float]
        [cl_ffi::cl_tags_prop_ty(prop as u32).unwrap() as usize]
}

/// Replacement for a retired spelling.
pub fn renamed(old: &str) -> Option<&'static str> {
    std::str::from_utf8(descriptor(
        cl_ffi::cl_tags_renamed(old.as_bytes()).unwrap(),
    )?)
    .ok()
}

pub(crate) fn html_tag(name: &str) -> Option<&'static str> {
    std::str::from_utf8(descriptor(
        cl_ffi::cl_tags_html_tag(name.as_bytes()).unwrap(),
    )?)
    .ok()
}

// Schema declaration order differs from wire order for props.
const fn prop_literal(wire: u16) -> PropId {
    let mut index = 0;
    while index < PropId::ALL.len() {
        if PropId::ALL[index] as u16 == wire {
            return PropId::ALL[index];
        }
        index += 1;
    }
    panic!("invalid fixed prop")
}

pub(crate) mod attrs;
pub(crate) mod validation;
pub(crate) use validation::{check_exclusion, flex_container, multicol_on_flex, validate_list};

mod tree;
mod requests;
pub(crate) use requests::host_transform_recipients;
