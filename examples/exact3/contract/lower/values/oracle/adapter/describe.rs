fn reason_parts(e: &StyleValueError) -> (u32, u32, &str) {
    match e {
        StyleValueError::WrongKind { expected, .. } => (0, 0, *expected),
        StyleValueError::BadEnv { refusal, .. } => (1, 0, refusal.reason()),
        StyleValueError::BadComparison { reason, .. } => (2, 0, *reason),
        StyleValueError::UnknownEnumValue { style } => (3, *style as u32, ""),
        StyleValueError::AutoNotAdmitted { .. } => (4, 0, ""),
        StyleValueError::OutOfRange { .. } => (5, 0, ""),
        StyleValueError::BadColor { .. } => (6, 0, ""),
        StyleValueError::BadShapeOutside { .. } => (7, 0, ""),
        StyleValueError::BadClipPath { .. } => (8, 0, ""),
        StyleValueError::BadAspectRatio { .. } => (9, 0, ""),
        StyleValueError::BadBackgroundImage { .. } => (10, 0, ""),
        StyleValueError::BadMaskImage { .. } => (11, 0, ""),
        StyleValueError::BadTextShadow { .. } => (12, 0, ""),
        StyleValueError::BadFontVariations { .. } => (13, 0, ""),
        StyleValueError::BadFontFeatures { .. } => (14, 0, ""),
        StyleValueError::BadCornerShape { .. } => (15, 0, ""),
        StyleValueError::BadDragTimeline { .. } => (16, 0, ""),
        StyleValueError::BadAnimationTimeline { .. } => (17, 0, ""),
        StyleValueError::BadAnimationRange { .. } => (18, 0, ""),
        StyleValueError::BadPositionTryFallbacks { .. } => (19, 0, ""),
        StyleValueError::BadTimelineScope { .. } => (20, 0, ""),
        StyleValueError::BadTimelineName { .. } => (21, 0, ""),
        StyleValueError::BadViewTimelineInset { .. } => (22, 0, ""),
        StyleValueError::BadTransition { .. } => (23, 0, ""),
        StyleValueError::BadPaint { .. } => (24, 0, ""),
        StyleValueError::BadDashArray { .. } => (25, 0, ""),
        StyleValueError::BadTransform { .. } => (26, 0, ""),
        StyleValueError::BadMarker { .. } => (27, 0, ""),
        StyleValueError::BadFilter { .. } => (28, 0, ""),
        StyleValueError::BadPaintOrder { .. } => (29, 0, ""),
        StyleValueError::BadTransformOrigin { .. } => (30, 0, ""),
        StyleValueError::BadAnimation { .. } => (31, 0, ""),
        StyleValueError::Unsupported { .. } => (32, 0, ""),
        StyleValueError::BadGridTracks { .. } => (33, 0, ""),
        StyleValueError::BadGridPlacement { .. } => (34, 0, ""),
        StyleValueError::BadTextStroke { reason, .. } => (35, 0, *reason),
        StyleValueError::BadSymbolPalette { .. } => (36, 0, ""),
        StyleValueError::BadRotateAxis { .. } => (37, 0, ""),
        StyleValueError::BadBoxShadow { .. } => (38, 0, ""),
        StyleValueError::BadBackdropFilter { reason, .. } => (39, 0, *reason),
    }
}
pub(crate) fn describe(e: &StyleValueError) -> String {
    let (code, row, reason) = reason_parts(e);
    let mut dst = vec![0; 8192 + reason.len()];
    let n = cl_ffi::cl_values_describe(code, row, reason.as_bytes(), &mut dst).unwrap();
    String::from_utf8(dst[..n as usize].to_vec()).unwrap()
}
