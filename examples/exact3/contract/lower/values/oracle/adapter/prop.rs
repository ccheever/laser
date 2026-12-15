pub(crate) fn prop_syntax(name: &str, prop: PropId) -> PropSyntax {
    use PropSyntax::*;
    let code = cl_ffi::cl_values_prop_syntax(name.as_bytes(), prop as u32).unwrap();
    crate::values_ffi::trace("prop");
    let payload = (code >> 8) as usize;
    match code & 255 {
        0 => Value,
        1 => Atoms,
        2 => ImageHint(WORDS[payload].1),
        3 => Words(WORDS[payload].1, WORDS[payload].0),
        4 => AriaWords(WORDS[payload].0, WORDS[payload].1),
        5 => GlassGroup,
        6 => IntersectMargin,
        7 => Symbol,
        8 => Material,
        9 => Role,
        10 => Target,
        11 => StatusBarStyle,
        12 => Detent,
        13 => ParagraphDirs,
        14 => SplitWidth,
        15 => Integer,
        16 => AriaBool,
        17 => Media(match payload {
            0 => media::Literal::Words(PRELOAD),
            1 => media::Literal::Controls,
            2 => media::Literal::Offset,
            3 => media::Literal::Fraction,
            4 => media::Literal::Rate,
            5 => media::Literal::Nonnegative,
            6 => media::Literal::Words(CROSS),
            _ => unreachable!(),
        }),
        _ => unreachable!(),
    }
}
