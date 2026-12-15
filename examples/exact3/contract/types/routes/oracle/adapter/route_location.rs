#[path = "location_input.rs"]
mod location_input;
pub(super) fn check_route_location(arg: &Expr, scope: &Scope, s: &Shapes) -> Result<(), TypeError> {
    let mut v = location_input::Location::new(arg, s);
    let mut h = vec![0; 256];
    let mut dst = vec![0; 256];
    loop {
        let word = k::ct_routes_location(
            &v.p,
            v.url.as_bytes(),
            v.words.as_bytes(),
            v.table.as_bytes(),
            b"",
            &mut h,
            &mut dst,
        )
        .unwrap();
        if word == u64::MAX {
            h.resize(h.len() * 2, 0);
            dst.resize(dst.len() * 2, 0);
            continue;
        }
        let code = (word >> 32) as u32;
        match code {
            0 => return Ok(()),
            1 | 3 => {
                dst.truncate(word as u32 as usize);
                return err(
                    if code == 1 {
                        "route-no-match"
                    } else {
                        "route-template"
                    },
                    String::from_utf8(dst).unwrap(),
                    arg.span(),
                );
            }
            2 => {
                v.p[1] = if route_matches(s.routes.as_ref().unwrap(), v.url) {
                    1
                } else {
                    2
                }
            }
            _ => {
                let i = (code - 4) as usize;
                let ty = infer(v.requests[i].1, scope, s).ok();
                v.reply(i, ty);
            }
        }
    }
}
