pub(crate) fn read(text: &str) -> Result<Svg, String> {
    let mut n = text.len() + 256;
    loop {
        let mut view = vec![0; n];
        let mut path = vec![0; n];
        let mut why = vec![0; n];
        let mut fix = vec![0; n];
        let mut m = [0; 5];
        let rc = asset_ffi::cl_icon_svg_read(
            text.as_bytes(),
            &mut vec![0; n],
            &mut vec![0; n],
            &mut vec![0; n],
            &mut vec![0; n],
            &mut vec![0; n],
            &mut vec![0; n],
            &mut view,
            &mut path,
            &mut why,
            &mut fix,
            &mut m,
        )
        .unwrap();
        let field = |mut v: Vec<u8>, i: usize| {
            v.truncate(m[i] as usize);
            String::from_utf8(v).unwrap()
        };
        match rc {
            2 => n *= 2,
            1 => return Err(field(view, 0)),
            0 => {
                return Ok(Svg {
                    view_box: field(view, 0),
                    path: field(path, 1),
                    even_odd: m[2] != 0,
                    not_template: (m[3] != 0).then(|| field(why, 3)),
                    fix: field(fix, 4),
                });
            }
            _ => unreachable!(),
        }
    }
}
