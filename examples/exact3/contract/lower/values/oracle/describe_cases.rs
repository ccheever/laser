fn describe_cases(buf: &mut String) {
    let style = StyleId::Width;
    for (id, e) in [
        (
            0,
            StyleValueError::WrongKind {
                style,
                expected: "a number",
            },
        ),
        (
            2,
            StyleValueError::BadComparison {
                style,
                reason: "reason",
            },
        ),
        (3, StyleValueError::UnknownEnumValue { style }),
        (4, StyleValueError::AutoNotAdmitted { style }),
        (5, StyleValueError::OutOfRange { style }),
        (6, StyleValueError::BadColor { style }),
        (7, StyleValueError::BadShapeOutside { style }),
        (8, StyleValueError::BadClipPath { style }),
        (9, StyleValueError::BadAspectRatio { style }),
        (10, StyleValueError::BadBackgroundImage { style }),
        (11, StyleValueError::BadMaskImage { style }),
        (12, StyleValueError::BadTextShadow { style }),
        (13, StyleValueError::BadFontVariations { style }),
        (14, StyleValueError::BadFontFeatures { style }),
        (15, StyleValueError::BadCornerShape { style }),
        (16, StyleValueError::BadDragTimeline { style }),
        (17, StyleValueError::BadAnimationTimeline { style }),
        (18, StyleValueError::BadAnimationRange { style }),
        (19, StyleValueError::BadPositionTryFallbacks { style }),
        (20, StyleValueError::BadTimelineScope { style }),
        (21, StyleValueError::BadTimelineName { style }),
        (22, StyleValueError::BadViewTimelineInset { style }),
        (23, StyleValueError::BadTransition { style }),
        (24, StyleValueError::BadPaint { style }),
        (25, StyleValueError::BadDashArray { style }),
        (26, StyleValueError::BadTransform { style }),
        (27, StyleValueError::BadMarker { style }),
        (28, StyleValueError::BadFilter { style }),
        (29, StyleValueError::BadPaintOrder { style }),
        (30, StyleValueError::BadTransformOrigin { style }),
        (31, StyleValueError::BadAnimation { style }),
        (32, StyleValueError::Unsupported { style }),
        (33, StyleValueError::BadGridTracks { style }),
        (34, StyleValueError::BadGridPlacement { style }),
        (
            35,
            StyleValueError::BadTextStroke {
                style,
                reason: "reason",
            },
        ),
        (36, StyleValueError::BadSymbolPalette { style }),
        (37, StyleValueError::BadRotateAxis { style }),
        (38, StyleValueError::BadBoxShadow { style }),
        (
            39,
            StyleValueError::BadBackdropFilter {
                style,
                reason: "reason",
            },
        ),
    ] {
        let reason = match &e {
            StyleValueError::WrongKind { expected, .. } => *expected,
            _ => "reason",
        };
        writeln!(
            buf,
            "describe\t{id}\t{}\t{}\t{}",
            style as u32,
            hex(reason),
            hex(describe(&e))
        )
        .unwrap();
    }
    for style in StyleId::ALL {
        if style.enum_names().is_empty() {
            continue;
        }
        let e = StyleValueError::UnknownEnumValue { style };
        writeln!(
            buf,
            "describe\t3\t{}\t\t{}",
            style as u32,
            hex(describe(&e))
        )
        .unwrap();
    }
}
