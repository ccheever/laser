use exact_kernel_style as exact_kernel_style_path;
use exact_kernel_style::error::*;
use exact_kernel_style::generated::{OpCode, PropId, PropKind, StyleId};
use exact_motion::{AnimationError, EasingError, Property, SpringError, TransitionError};

mod laser_style_record {
    #[derive(Default)]
    pub struct KsError {
        pub domain: u32,
        pub tag: u32,
        pub row: u32,
        pub detail: u32,
        pub needed: u64,
        pub available: u64,
    }
}
include!("error_input.inc");

fn pack(bytes: &mut Vec<u8>, e: &laser_style_record::KsError) {
    for value in [e.domain, e.tag, e.row, e.detail] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(e.needed.to_le_bytes());
    bytes.extend(e.available.to_le_bytes());
}

fn record(
    (input, text): (laser_style_record::KsError, &str),
    debug: String,
    pretty: String,
    lower: String,
    upper: String,
    display: String,
    converted: Option<laser_style_record::KsError>,
) {
    let mut bytes = Vec::new();
    pack(&mut bytes, &input);
    if let Some(target) = converted {
        pack(&mut bytes, &target);
    }
    for n in [
        text.len(),
        debug.len(),
        display.len(),
        pretty.len(),
        lower.len(),
        upper.len(),
    ] {
        bytes.extend((n as u32).to_le_bytes());
    }
    bytes.extend(text.as_bytes());
    bytes.extend(debug.as_bytes());
    bytes.extend(display.as_bytes());
    bytes.extend(pretty.as_bytes());
    bytes.extend(lower.as_bytes());
    bytes.extend(upper.as_bytes());
    print!("error ");
    for b in bytes {
        print!("{b:02x}");
    }
    println!();
}
fn domain(e: StyleDomainError) {
    let target = DecodeError::from(e);
    record(
        ks_pack_styledomainerror(&e),
        format!("{e:?}"),
        format!("{e:#?}"),
        format!("{e:x?}"),
        format!("{e:#X?}"),
        String::new(),
        Some(ks_pack_decodeerror(&target).0),
    );
    decode(target);
}
fn decode(e: DecodeError) {
    record(
        ks_pack_decodeerror(&e),
        format!("{e:?}"),
        format!("{e:#?}"),
        format!("{e:x?}"),
        format!("{e:#X?}"),
        e.to_string(),
        None,
    );
}
fn style_value(e: StyleValueError) {
    record(
        ks_pack_stylevalueerror(&e),
        format!("{e:?}"),
        format!("{e:#?}"),
        format!("{e:x?}"),
        format!("{e:#X?}"),
        e.to_string(),
        None,
    );
}
const MSG: &str = "name\t\r\n\0\u{1b}\u{a0}Ωé界'\"\\";
fn eq_pair(
    (a, x): (laser_style_record::KsError, &str),
    (b, y): (laser_style_record::KsError, &str),
    equal: bool,
) {
    let mut bytes = Vec::new();
    pack(&mut bytes, &a);
    pack(&mut bytes, &b);
    bytes.extend((x.len() as u32).to_le_bytes());
    bytes.extend((y.len() as u32).to_le_bytes());
    bytes.push(u8::from(equal));
    bytes.extend(x.as_bytes());
    bytes.extend(y.as_bytes());
    print!("equality ");
    for b in bytes {
        print!("{b:02x}");
    }
    println!();
}
macro_rules! pairs {
    ($pack:ident, $items:expr) => {
        for left in &$items {
            for right in &$items {
                eq_pair($pack(left), $pack(right), left == right);
            }
        }
    };
}
fn main() {
    pairs!(
        ks_pack_styledomainerror,
        [
            StyleDomainError::AutoNotAdmitted(StyleId::Width),
            StyleDomainError::PercentNotAdmitted(StyleId::Width),
            StyleDomainError::AutoNotAdmitted(StyleId::Height),
            StyleDomainError::InvalidTransition(TransitionError::NegativeDuration),
            StyleDomainError::InvalidTransition(TransitionError::TooMany),
            StyleDomainError::InvalidTransition(TransitionError::NonFinite("a")),
            StyleDomainError::InvalidTransition(TransitionError::NonFinite("A")),
        ]
    );
    pairs!(
        ks_pack_decodeerror,
        [
            DecodeError::Truncated {
                needed: 1,
                available: 0
            },
            DecodeError::Truncated {
                needed: 2,
                available: 0
            },
            DecodeError::Truncated {
                needed: 2,
                available: 1
            },
            DecodeError::NonFinite(StyleId::Width)
        ]
    );
    pairs!(
        ks_pack_stylevalueerror,
        [
            StyleValueError::WrongKind {
                style: StyleId::Width,
                expected: ""
            },
            StyleValueError::WrongKind {
                style: StyleId::Width,
                expected: "α"
            },
            StyleValueError::WrongKind {
                style: StyleId::Width,
                expected: "αβ"
            },
            StyleValueError::WrongKind {
                style: StyleId::Height,
                expected: "α"
            }
        ]
    );
    style_value(StyleValueError::WrongKind {
        style: StyleId::Width,
        expected: "a { (x), } \" \u{1} \u{2} \u{3} \n \\ end",
    });
    style_value(StyleValueError::WrongKind { style: StyleId::Width, expected: "long text Å long text Å long text Å long text Å long text Å long text Å long text Å long text Å long text Å long text Å long text Å long text Å long text Å long text Å long text Å long text Å long text Å long text Å long text Å long text Å long text Å long text Å long text Å long text Å long text Å " });
    domain(StyleDomainError::InvalidLineHeight);
    domain(StyleDomainError::NonFinite(StyleId::ScrollEdgeEffectHidden));
    domain(StyleDomainError::AutoNotAdmitted(
        StyleId::ScrollEdgeEffectHidden,
    ));
    domain(StyleDomainError::PercentNotAdmitted(
        StyleId::ScrollEdgeEffectHidden,
    ));
    domain(StyleDomainError::TooManyTracks {
        style: StyleId::ScrollEdgeEffectHidden,
        count: usize::MAX,
    });
    domain(StyleDomainError::InvalidGridTrack(
        StyleId::ScrollEdgeEffectHidden,
    ));
    domain(StyleDomainError::InvalidGridSpan(
        StyleId::ScrollEdgeEffectHidden,
    ));
    domain(StyleDomainError::InvalidTransition(
        TransitionError::TooMany,
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::NonFinite(MSG),
    ));
    decode(DecodeError::InvalidRelativeLength);
    decode(DecodeError::InvalidLineHeight);
    decode(DecodeError::Truncated {
        needed: usize::MAX,
        available: 0,
    });
    decode(DecodeError::BadColorValue(255));
    decode(DecodeError::BadAutoI32(255));
    decode(DecodeError::BadMagic);
    decode(DecodeError::BadClipPath);
    decode(DecodeError::BadShapeOutside);
    decode(DecodeError::BadAspectRatio);
    decode(DecodeError::BadBackgroundImage);
    decode(DecodeError::BadBoxShadow);
    decode(DecodeError::BadBackdropFilter);
    decode(DecodeError::BadRotateAxis);
    decode(DecodeError::BadSymbolPalette);
    decode(DecodeError::BadTextShadow);
    decode(DecodeError::BadFontVariations);
    decode(DecodeError::BadFontFeatures);
    decode(DecodeError::BadMaskImage);
    decode(DecodeError::BadCornerShape);
    decode(DecodeError::BadDragTimeline);
    decode(DecodeError::BadAnimationTimeline);
    decode(DecodeError::BadAnimationRange);
    decode(DecodeError::BadTimelineScope);
    decode(DecodeError::BadTimelineName);
    decode(DecodeError::BadViewTimelineInset);
    decode(DecodeError::BadPositionTryFallbacks);
    decode(DecodeError::BadPaint);
    decode(DecodeError::BadDashArray);
    decode(DecodeError::BadTransform);
    decode(DecodeError::BadTransformOrigin);
    decode(DecodeError::BadPaintOrder);
    decode(DecodeError::BadMarker);
    decode(DecodeError::BadFilter);
    decode(DecodeError::BadAnimation);
    decode(DecodeError::InvalidAnimation(AnimationError::NonFinite(
        MSG,
    )));
    decode(DecodeError::UnsupportedRevision(65535));
    decode(DecodeError::SchemaDigestMismatch {
        expected: u64::MAX,
        actual: 1000,
    });
    decode(DecodeError::BadHeaderLength(65535));
    decode(DecodeError::FrameLengthMismatch {
        declared: u32::MAX,
        actual: usize::MAX,
    });
    decode(DecodeError::FrameNotAligned(u32::MAX));
    decode(DecodeError::ReservedFlags);
    decode(DecodeError::NonZeroPadding { offset: usize::MAX });
    decode(DecodeError::UnknownOpcode(65535));
    decode(DecodeError::UnknownNodeType(255));
    decode(DecodeError::UnknownProp(65535));
    decode(DecodeError::UnknownPropKind(255));
    decode(DecodeError::PropKindMismatch {
        prop: PropId::Decoding,
        expected: PropKind::Str,
        actual: PropKind::Float,
    });
    decode(DecodeError::UnknownEnumValue {
        style: StyleId::ScrollEdgeEffectHidden,
        value: 255,
    });
    decode(DecodeError::AutoNotAdmitted {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    decode(DecodeError::PercentNotAdmitted {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    decode(DecodeError::UnknownDimensionKind(255));
    decode(DecodeError::InvalidComparison);
    decode(DecodeError::UnknownTrackKind(255));
    decode(DecodeError::TooManyTracks(usize::MAX));
    decode(DecodeError::InvalidGridTrack);
    decode(DecodeError::UnknownPlacementKind(255));
    decode(DecodeError::InvalidGridSpan);
    decode(DecodeError::TooManyTransitions(255));
    decode(DecodeError::UnknownTransitionProperty(255));
    decode(DecodeError::UnknownEasing(255));
    decode(DecodeError::UnknownStepPosition(255));
    decode(DecodeError::TooManyEasingStops(255));
    decode(DecodeError::InvalidTransition(TransitionError::TooMany));
    decode(DecodeError::ReservedMaskBits);
    decode(DecodeError::TooManyChildren(u32::MAX));
    decode(DecodeError::TooManyLooks(255));
    decode(DecodeError::LookState(255));
    decode(DecodeError::InvalidUtf8);
    decode(DecodeError::StringTooLong(u32::MAX));
    decode(DecodeError::TrailingPayload {
        opcode: OpCode::SetLooks,
        remaining: usize::MAX,
    });
    decode(DecodeError::PayloadOverrun {
        opcode: OpCode::SetLooks,
        declared: u32::MAX,
    });
    decode(DecodeError::NonFinite(StyleId::ScrollEdgeEffectHidden));
    decode(DecodeError::SectionOverrun { declared: u32::MAX });
    decode(DecodeError::ChecksumMismatch { section: u32::MAX });
    decode(DecodeError::MissingSection { section: u32::MAX });
    decode(DecodeError::UnexpectedSectionCount(u32::MAX));
    decode(DecodeError::UnexpectedSection {
        index: 42,
        expected: 42,
        actual: u32::MAX,
    });
    decode(DecodeError::InvalidSectionLayout { section: u32::MAX });
    decode(DecodeError::TrailingSection {
        section: u32::MAX,
        remaining: usize::MAX,
    });
    decode(DecodeError::UnknownRowFlags {
        row: 42,
        flags: 255,
    });
    decode(DecodeError::DuplicateNode { row: 42, id: 19 });
    decode(DecodeError::NonFiniteFrame { row: 42 });
    decode(DecodeError::InvalidTopology { row: 42 });
    decode(DecodeError::NonCanonicalBool(255));
    decode(DecodeError::DuplicateProp {
        row: 42,
        prop: PropId::Decoding,
    });
    decode(DecodeError::NonFiniteProp {
        row: 42,
        prop: PropId::Decoding,
    });
    style_value(StyleValueError::WrongKind {
        style: StyleId::ScrollEdgeEffectHidden,
        expected: MSG,
    });
    style_value(StyleValueError::UnknownEnumValue {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::AutoNotAdmitted {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::OutOfRange {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadColor {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::Unsupported {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadGridTracks {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadGridPlacement {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadEnv {
        style: StyleId::ScrollEdgeEffectHidden,
        refusal: EnvRefusal::IndexForm,
    });
    style_value(StyleValueError::BadComparison {
        style: StyleId::ScrollEdgeEffectHidden,
        reason: MSG,
    });
    style_value(StyleValueError::BadTransition {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadShapeOutside {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadClipPath {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadAspectRatio {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadBackgroundImage {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadTextShadow {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadFontVariations {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadFontFeatures {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadMaskImage {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadCornerShape {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadDragTimeline {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadAnimationTimeline {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadAnimationRange {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadTimelineScope {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadTimelineName {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadViewTimelineInset {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadPositionTryFallbacks {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadRotateAxis {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadSymbolPalette {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadTextStroke {
        style: StyleId::ScrollEdgeEffectHidden,
        reason: MSG,
    });
    style_value(StyleValueError::BadBoxShadow {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadBackdropFilter {
        style: StyleId::ScrollEdgeEffectHidden,
        reason: MSG,
    });
    style_value(StyleValueError::BadPaint {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadDashArray {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadTransform {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadTransformOrigin {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadPaintOrder {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadMarker {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadFilter {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    style_value(StyleValueError::BadAnimation {
        style: StyleId::ScrollEdgeEffectHidden,
    });
    domain(StyleDomainError::InvalidTransition(
        TransitionError::TooMany,
    ));
    domain(StyleDomainError::InvalidTransition(
        TransitionError::NonFinite(MSG),
    ));
    domain(StyleDomainError::InvalidTransition(
        TransitionError::NegativeDuration,
    ));
    domain(StyleDomainError::InvalidTransition(
        TransitionError::SpringDeclaresDuration,
    ));
    domain(StyleDomainError::InvalidTransition(
        TransitionError::SpringNegativeDelay,
    ));
    domain(StyleDomainError::InvalidTransition(
        TransitionError::Easing(EasingError::ZeroSteps),
    ));
    domain(StyleDomainError::InvalidTransition(
        TransitionError::Spring(SpringError::NonFinite(MSG)),
    ));
    domain(StyleDomainError::InvalidAnimation(AnimationError::TooMany));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::TooManyKeyframes,
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::TooManyValues,
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::D),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::NonFinite(MSG),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::NegativeDuration,
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::NegativeCount,
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::OffsetOutOfRange,
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Unordered,
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::ValueShape,
    ));
    domain(StyleDomainError::InvalidAnimation(AnimationError::Easing(
        EasingError::ZeroSteps,
    )));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::HalfShadow,
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::DarkWithoutLight(Property::D),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::AxesDiffer,
    ));
    domain(StyleDomainError::InvalidAnimation(AnimationError::Endless));
    decode(DecodeError::PayloadOverrun {
        opcode: OpCode::CreateView,
        declared: 98,
    });
    decode(DecodeError::PayloadOverrun {
        opcode: OpCode::DestroyView,
        declared: 98,
    });
    decode(DecodeError::PayloadOverrun {
        opcode: OpCode::SetProp,
        declared: 98,
    });
    decode(DecodeError::PayloadOverrun {
        opcode: OpCode::ClearProp,
        declared: 98,
    });
    decode(DecodeError::PayloadOverrun {
        opcode: OpCode::SetStyle,
        declared: 98,
    });
    decode(DecodeError::PayloadOverrun {
        opcode: OpCode::ClearStyle,
        declared: 98,
    });
    decode(DecodeError::PayloadOverrun {
        opcode: OpCode::SetChildren,
        declared: 98,
    });
    decode(DecodeError::PayloadOverrun {
        opcode: OpCode::AttachRoot,
        declared: 98,
    });
    decode(DecodeError::PayloadOverrun {
        opcode: OpCode::SetLooks,
        declared: 98,
    });
    decode(DecodeError::PropKindMismatch {
        prop: PropId::TipDone,
        expected: PropKind::Str,
        actual: PropKind::Int,
    });
    decode(DecodeError::PropKindMismatch {
        prop: PropId::TipDone,
        expected: PropKind::Bool,
        actual: PropKind::Int,
    });
    decode(DecodeError::PropKindMismatch {
        prop: PropId::TipDone,
        expected: PropKind::Int,
        actual: PropKind::Int,
    });
    decode(DecodeError::PropKindMismatch {
        prop: PropId::TipDone,
        expected: PropKind::Float,
        actual: PropKind::Int,
    });
    style_value(StyleValueError::BadEnv {
        style: StyleId::Width,
        refusal: EnvRefusal::IndexCount,
    });
    style_value(StyleValueError::BadEnv {
        style: StyleId::Width,
        refusal: EnvRefusal::IndexForm,
    });
    style_value(StyleValueError::BadEnv {
        style: StyleId::Width,
        refusal: EnvRefusal::IndexRange,
    });
    style_value(StyleValueError::BadEnv {
        style: StyleId::Width,
        refusal: EnvRefusal::UnknownVariable,
    });
    style_value(StyleValueError::BadEnv {
        style: StyleId::Width,
        refusal: EnvRefusal::Unlinked,
    });
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::Translate),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::Scale),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::Rotate),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::Opacity),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::Height),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::StrokeDashoffset),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::R),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::Color),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::BackgroundColor),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::Fill),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::Stroke),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::Cx),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::Cy),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::X),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::Y),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::Rx),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::Ry),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::BorderTopColor),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::BorderRightColor),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::BorderBottomColor),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::BorderLeftColor),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::TintColor),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::BoxShadow),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::ShadowColor),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::FontWeight),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::FontStretch),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::FontVariationSettings),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::Layout),
    ));
    domain(StyleDomainError::InvalidAnimation(
        AnimationError::Repeated(Property::D),
    ));
    domain(StyleDomainError::InvalidAnimation(AnimationError::Easing(
        EasingError::NonFinite,
    )));
    domain(StyleDomainError::InvalidAnimation(AnimationError::Easing(
        EasingError::ControlPointOutOfRange,
    )));
    domain(StyleDomainError::InvalidAnimation(AnimationError::Easing(
        EasingError::ZeroSteps,
    )));
    domain(StyleDomainError::InvalidAnimation(AnimationError::Easing(
        EasingError::JumpNoneNeedsTwoSteps,
    )));
    domain(StyleDomainError::InvalidAnimation(AnimationError::Easing(
        EasingError::TooFewStops,
    )));
    domain(StyleDomainError::InvalidAnimation(AnimationError::Easing(
        EasingError::StopsNotSorted,
    )));
    domain(StyleDomainError::InvalidAnimation(AnimationError::Easing(
        EasingError::StopOutOfRange,
    )));
    domain(StyleDomainError::InvalidAnimation(AnimationError::Easing(
        EasingError::TooManyStops,
    )));
    domain(StyleDomainError::InvalidTransition(
        TransitionError::Spring(SpringError::NonFinite(MSG)),
    ));
    domain(StyleDomainError::InvalidTransition(
        TransitionError::Spring(SpringError::NonPositiveStiffness),
    ));
    domain(StyleDomainError::InvalidTransition(
        TransitionError::Spring(SpringError::NegativeDamping),
    ));
    domain(StyleDomainError::InvalidTransition(
        TransitionError::Spring(SpringError::NonPositiveMass),
    ));
    domain(StyleDomainError::InvalidTransition(
        TransitionError::Spring(SpringError::OutOfRange),
    ));
    for style in StyleId::ALL {
        decode(DecodeError::NonFinite(style));
    }
    for id in 0..=331 {
        if let Some(prop) = PropId::from_wire(id) {
            decode(DecodeError::DuplicateProp { row: 5, prop });
        }
    }
}
