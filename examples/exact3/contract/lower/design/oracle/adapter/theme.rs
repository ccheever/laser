pub(crate) fn check_pins(text: &str, axes: &[(String, Vec<String>)]) -> Result<(), String> {
    fn put(buf: &mut Vec<u8>, s: &str) {
        buf.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
        buf.extend(s.as_bytes());
    }
    let mut buf = Vec::new();
    for (name, values) in axes {
        put(&mut buf, name);
        buf.extend(u32::try_from(values.len()).unwrap().to_le_bytes());
        for value in values {
            put(&mut buf, value);
        }
    }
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
