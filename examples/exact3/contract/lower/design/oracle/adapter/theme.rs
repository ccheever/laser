pub(crate) fn check_pins(text: &str, axes: &[(String, Vec<String>)]) -> Result<(), String> {
    let buf = design_packet::pack_axes(axes);
    let mut dst = vec![0; 2 * text.len() + buf.len() + 128];
    let n =
        crate::ffi::cl_theme_check_pins(text.as_bytes(), &buf, &mut vec![0; axes.len()], &mut dst)
            .unwrap();
    assert_ne!(n, u32::MAX);
    dst.truncate(n as usize);
    if n == 0 {
        Ok(())
    } else {
        Err(String::from_utf8(dst).unwrap())
    }
}

fn kind_code(kind: forma::Kind) -> Option<u8> {
    u8::try_from(crate::ffi::cl_theme_kernel_kind(kind as u32).unwrap()).ok()
}

pub(crate) fn stand_in_profiles(design: &mut forma::Design) {
    for t in &mut design.tokens {
        let mut packet = vec![];
        for s in std::iter::once(&t.value).chain(t.whens.iter().map(|w| &w.value)) {
            packet.extend(u32::try_from(s.value.len()).unwrap().to_le_bytes());
            packet.extend(s.value.as_bytes());
        }
        match crate::ffi::cl_theme_stand_in_profiles(&packet).unwrap() {
            0 => {}
            1 => {
                t.value.value = "transparent".into();
                t.whens.clear();
                t.meta.clear();
            }
            _ => panic!("malformed value packet"),
        }
    }
}

pub(crate) fn measure_written(cx: &LowerCx, text: &str) -> Option<(forma::Kind, Vec<String>)> {
    let mut packet = vec![];
    for (s, ..) in &cx.measures {
        packet.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
        packet.extend(s.as_bytes());
    }
    let i = crate::ffi::cl_theme_measure_written(&packet, text.as_bytes()).unwrap();
    cx.measures
        .get(i as usize)
        .map(|(_, kind, values)| (*kind, values.clone()))
}

pub(crate) fn number_tokens(cx: &LowerCx) -> bool {
    let kinds: Vec<_> = cx.measures.iter().map(|(_, kind, _)| *kind as u8).collect();
    crate::ffi::cl_theme_number_tokens(&kinds).unwrap()
}

pub(crate) fn role_named(name: &str) -> Option<(u8, String)> {
    let mut out = [0; 256];
    let result = crate::ffi::cl_theme_role_named(name.as_bytes(), &mut out).unwrap();
    assert_ne!(result, u64::MAX);
    let id = u8::try_from(result >> 32).ok()?;
    Some((
        id,
        String::from_utf8(out[..result as u32 as usize].to_vec()).unwrap(),
    ))
}

pub(crate) fn set_mode_args(cx: &LowerCx, args: &[Expr], span: Span) -> Result<(), LowerError> {
    let literal = |i: usize| match args.get(i) {
        Some(Expr::Str(s, _)) => Some(s.as_str()),
        _ => None,
    };
    let axis = literal(0);
    let value = literal(1);
    let buf = design_packet::pack_axes(&cx.axes);
    let mut out =
        vec![0; 128 + buf.len() + axis.unwrap_or_default().len() + value.unwrap_or_default().len()];
    let n = crate::ffi::cl_theme_set_mode_args(
        args.len().try_into().unwrap(),
        axis.is_some(),
        value.is_some(),
        axis.unwrap_or_default().as_bytes(),
        value.unwrap_or_default().as_bytes(),
        &buf,
        &mut vec![0; cx.axes.len()],
        &mut out,
    )
    .unwrap();
    assert_ne!(n, u32::MAX);
    if n == 0 {
        return Ok(());
    }
    out.truncate(n as usize);
    Err(LowerError {
        id: "forma-mode",
        message: String::from_utf8(out).unwrap(),
        span,
    })
}

fn token_span_in(
    package_sources: &[u32],
    params: &[crate::params::ParamToken],
    origin: &Origin,
    line: u32,
    col: u32,
) -> Span {
    let (tag, payload, inline) = match origin {
        Origin::File(id) => (0, *id, &[][..]),
        Origin::Inline(spans) => (1, spans.len().try_into().unwrap(), spans.as_slice()),
    };
    fn loan(items: impl Iterator<Item=Span>) -> Vec<u32> {
        items.enumerate().flat_map(|(i,s)| {
            let id = u32::try_from(i).unwrap();
            [id,s.source_id,s.line,s.col,s.end_col,id]
        }).collect()
    }
    let defaults=loan(params.iter().map(|p|p.param.default_span));
    let lines=loan(inline.iter().copied());
    let mut s = [0; 5];
    let answer=crate::ffi::cl_theme_location(package_sources,&defaults,&lines,tag,payload,line,col,&mut s).unwrap();
    let id=answer as u32 as usize;
    match answer >> 32 {
        0 => Span::default(),
        1 => Span::at(s[1], s[2], s[3], s[0]),
        2 => params[id].param.default_span,
        3 => inline[id],
        _ => unreachable!(),
    }
}

pub(crate) fn inline_design(theme: &contract_syntax::ThemeDecl) -> forma::Design {
    let input=design_doc::Input::project(None,Some(theme));
    let (rows,css)=input.read();
    let tokens=rows[4..].chunks_exact(4).map(|r|{
        let at=|value|forma::At{value,line:r[0],col:1};
        let value=String::from_utf8(css[r[2] as usize..r[3] as usize].to_vec()).unwrap();
        forma::Token{name:at(input.name(r[1])),kind:None,value:at(value),whens:vec![],meta:vec![]}
    }).collect();
    forma::Design{name:"app".into(),tokens,..Default::default()}
}

fn parses(text: &str) -> bool {
    use exact_kernel_style::style::{profiled,wide};
    let profiles=profiled::design_profile_names();
    let got=crate::ffi::cl_theme_color_read(text.as_bytes(),&profiles,wide::limited(),
        &mut vec![0;text.len()]).unwrap();
    assert!(got<=1);
    got!=0
}
