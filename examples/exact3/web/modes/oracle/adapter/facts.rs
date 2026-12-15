use crate::plan::Plan;

pub fn axes(p: &Plan) -> Vec<u8> {
    let mut table = vec![0; 120];
    let n = p.axes.len() as u32;
    table[0..4].copy_from_slice(&120u32.to_le_bytes());
    table[4..8].copy_from_slice(&(2 * n).to_le_bytes());
    table[112..116].copy_from_slice(&(120 + 8 * n).to_le_bytes());
    table[116..120].copy_from_slice(&n.to_le_bytes());
    let mut data = Vec::new();
    for row in p.axes.iter() {
        for id in [row.name, row.values] {
            let s = p.str(id);
            table.extend((120 + 16 * n + data.len() as u32).to_le_bytes());
            data.extend((s.len() as u32).to_le_bytes());
            data.extend(s.as_bytes());
        }
    }
    for i in 0..2 * n {
        table.extend(i.to_le_bytes());
    }
    table.extend(data);
    table
}
pub fn effects(p: &Plan) -> u32 {
    p.router.is_some() as u32
        | ((p.resources.is_empty() as u32 ^ 1) << 1)
        | ((p.mutations.is_empty() as u32 ^ 1) << 2)
        | ((p.timers.is_empty() as u32 ^ 1) << 3)
        | ((crate::commands::enabled(p) as u32) << 4)
}
pub fn pairs(items: Vec<(String, String)>) -> Vec<u8> {
    let mut data = Vec::new();
    for (k, v) in items {
        for s in [k, v] {
            data.extend((s.len() as u32).to_le_bytes());
            data.extend(s.bytes());
        }
    }
    data
}

// Borrowed Exact values are transported in declaration-independent
// preorder. No formatting, quoting, or failure selection happens here.
use exact_kernel_style::{StyleId, StyleValueError};
use exact_plan::Value;
use exact_plan_kernel_helpers::bridge::BridgeError;

fn packet(root: &Value) -> Vec<u8> {
    let mut stack = vec![root];
    let mut data = Vec::new();
    while let Some(v) = stack.pop() {
        match v {
            Value::Number(x) => {
                data.push(0);
                data.extend(x.to_le_bytes());
            }
            Value::Bool(x) => data.push(1 + *x as u8),
            v @ exact_plan::str_value!() => {
                let s = v.as_str().unwrap();
                data.push(3);
                data.extend((s.len() as u32).to_le_bytes());
                data.extend(s.bytes());
            }
            Value::Unit => data.push(4),
            Value::Option(None) => data.push(5),
            Value::Option(Some(item)) => {
                data.push(6);
                stack.push(item);
            }
            Value::List(items) | Value::Record(items) => {
                data.push(if matches!(v, Value::List(_)) { 7 } else { 8 });
                data.extend((items.len() as u32).to_le_bytes());
                stack.extend(items.iter().rev());
            }
        }
    }
    data
}

fn style_fields(err: &StyleValueError) -> (u32, StyleId, &str) {
    match *err {
        StyleValueError::WrongKind { style, expected } => (0, style, expected),
        StyleValueError::UnknownEnumValue { style } => (1, style, ""),
        StyleValueError::AutoNotAdmitted { style } => (2, style, ""),
        StyleValueError::OutOfRange { style } => (3, style, ""),
        StyleValueError::BadColor { style } => (4, style, ""),
        StyleValueError::Unsupported { style } => (5, style, ""),
        StyleValueError::BadGridTracks { style } => (6, style, ""),
        StyleValueError::BadGridPlacement { style } => (7, style, ""),
        StyleValueError::BadEnv { style, refusal } => (8, style, refusal.reason()),
        StyleValueError::BadComparison { style, reason } => (9, style, reason),
        StyleValueError::BadTransition { style } => (10, style, ""),
        StyleValueError::BadShapeOutside { style } => (11, style, ""),
        StyleValueError::BadClipPath { style } => (12, style, ""),
        StyleValueError::BadAspectRatio { style } => (13, style, ""),
        StyleValueError::BadBackgroundImage { style } => (14, style, ""),
        StyleValueError::BadTextShadow { style } => (15, style, ""),
        StyleValueError::BadFontVariations { style } => (16, style, ""),
        StyleValueError::BadFontFeatures { style } => (17, style, ""),
        StyleValueError::BadMaskImage { style } => (18, style, ""),
        StyleValueError::BadCornerShape { style } => (19, style, ""),
        StyleValueError::BadDragTimeline { style } => (20, style, ""),
        StyleValueError::BadAnimationTimeline { style } => (21, style, ""),
        StyleValueError::BadAnimationRange { style } => (22, style, ""),
        StyleValueError::BadTimelineScope { style } => (23, style, ""),
        StyleValueError::BadTimelineName { style } => (24, style, ""),
        StyleValueError::BadViewTimelineInset { style } => (25, style, ""),
        StyleValueError::BadPositionTryFallbacks { style } => (26, style, ""),
        StyleValueError::BadRotateAxis { style } => (27, style, ""),
        StyleValueError::BadSymbolPalette { style } => (28, style, ""),
        StyleValueError::BadTextStroke { style, reason } => (29, style, reason),
        StyleValueError::BadBoxShadow { style } => (30, style, ""),
        StyleValueError::BadBackdropFilter { style, reason } => (31, style, reason),
        StyleValueError::BadPaint { style } => (32, style, ""),
        StyleValueError::BadDashArray { style } => (33, style, ""),
        StyleValueError::BadTransform { style } => (34, style, ""),
        StyleValueError::BadTransformOrigin { style } => (35, style, ""),
        StyleValueError::BadPaintOrder { style } => (36, style, ""),
        StyleValueError::BadMarker { style } => (37, style, ""),
        StyleValueError::BadFilter { style } => (38, style, ""),
        StyleValueError::BadAnimation { style } => (39, style, ""),
    }
}
pub fn error_fields<'a>(
    err: &'a BridgeError,
    actual: &str,
) -> (u32, u32, u32, &'a str, &'a str, Vec<u8>) {
    match err {
        BridgeError::UnknownProp(id) => (0, 0, *id as u32, "", "", vec![]),
        BridgeError::UnknownStyle(id) => (1, 0, *id as u32, "", "", vec![]),
        BridgeError::PropKind { prop, value } => (2, 0, *prop as u32, "", "", packet(value)),
        BridgeError::Unset(id) => (3, 0, *id as u32, "", "", vec![]),
        BridgeError::Style(e) => {
            let (detail, style, reason) = style_fields(e);
            (
                4,
                detail,
                style as u32,
                style.name(),
                reason,
                actual.as_bytes().to_vec(),
            )
        }
        BridgeError::StyleKind { style, value } => (5, 0, *style as u32, "", "", packet(value)),
        BridgeError::FontStack { index, stacks } => (
            6,
            0,
            *index,
            "",
            "",
            (*stacks as u64).to_le_bytes().to_vec(),
        ),
    }
}
