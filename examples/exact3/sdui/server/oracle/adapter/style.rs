fn template_error(kind: u32, detail: u32, name: &str, screen: &str, hint: &str) -> TemplateError {
    let mut dst = vec![0; name.len() + screen.len() + hint.len() + 512];
    let r = ffi::ss_template_error(
        kind,
        detail,
        name.as_bytes(),
        screen.as_bytes(),
        hint.as_bytes(),
        &mut dst,
    )
    .unwrap();
    assert_ne!(r, 0);
    let (msg, fix) = dst[..(r >> 32) as usize].split_at(r as u32 as usize);
    let code = match kind {
        1 => "DEPTH_EXCEEDED",
        2 => "UNKNOWN_STYLE",
        3 => "BUDGET_EXCEEDED",
        4 => "DUPLICATE_SLOT",
        6 => "UNKNOWN_SLOT",
        7 => "STRING_TOO_LONG",
        8 => "TOO_MANY_PATCHES",
        9 => "SEQ_OVERFLOW",
        _ => "WIRE_LIMIT",
    };
    TemplateError {
        code,
        message: std::str::from_utf8(msg).unwrap().into(),
        fix: (!fix.is_empty()).then(|| std::str::from_utf8(fix).unwrap().into()),
    }
}
impl From<StylePreset> for StyleSpec {
    fn from(p: StylePreset) -> Self {
        let raw = u64::from_le_bytes([
            p.surface, p.tone, p.emphasis, p.padding, p.gap, p.align, 0, 0,
        ]);
        let mut dst = [0; 128];
        let mut ends = [0; 6];
        assert!(ffi::ss_style_spec_from_preset(raw, &mut dst, &mut ends).unwrap());
        let mut strings = ends.into_iter().scan(0, |start, end| {
            let b = &dst[*start..end as usize];
            *start = end as usize;
            Some((!b.is_empty()).then(|| std::str::from_utf8(b).unwrap().to_owned()))
        });
        Self {
            surface: strings.next().unwrap(),
            tone: strings.next().unwrap(),
            emphasis: strings.next().unwrap(),
            padding: strings.next().unwrap(),
            gap: strings.next().unwrap(),
            align: strings.next().unwrap(),
        }
    }
}
impl StyleSpec {
    pub fn to_preset(&self) -> Result<StylePreset, TemplateError> {
        let fields = [
            &self.surface,
            &self.tone,
            &self.emphasis,
            &self.padding,
            &self.gap,
            &self.align,
        ];
        let mut s = vec![];
        for field in fields {
            if let Some(name) = field {
                s.extend((name.len() as u32).to_le_bytes());
                s.extend(name.as_bytes());
            } else {
                s.extend(u32::MAX.to_le_bytes())
            }
        }
        let r = ffi::ss_style_spec_to_preset(&s).unwrap();
        if r >> 63 != 0 {
            return Err(template_error(
                2,
                r as u32,
                fields[r as u32 as usize].as_deref().unwrap(),
                "",
                "",
            ));
        }
        let [surface, tone, emphasis, padding, gap, align, ..] = r.to_le_bytes();
        Ok(StylePreset {
            surface,
            tone,
            emphasis,
            padding,
            gap,
            align,
        })
    }
}
