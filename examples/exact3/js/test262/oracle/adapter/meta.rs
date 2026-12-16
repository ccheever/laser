pub fn parse(source: &str) -> Result<Meta, String> {
    if source.len() > PAGE {
        return paged(source, PAGE, false).map(|x| x.0);
    }
    use crate::ffi::*;
    let mut spans = vec![0; t262_workspace(0).unwrap() as usize];
    let n = loop {
        let n = t262_parse(source.as_bytes(), &mut spans).unwrap();
        if n != -6 {
            break n;
        }
        let next = t262_workspace(spans.len() as u32).unwrap() as usize;
        assert!(next > spans.len(), "metadata exceeds ABI index range");
        spans.resize(next, 0);
    };
    let text = |r: &[u32]| &source[r[1] as usize..r[2] as usize];
    let phase = match n {
        -5..=-1 => {
            let phase = if n == -4 { text(&spans) } else { "" };
            let mut dst = vec![0; 64 + phase.len() * 10];
            let len = t262_meta_error(n, phase.as_bytes(), &mut dst).unwrap();
            assert_ne!(len, u32::MAX);
            dst.truncate(len as usize);
            return Err(String::from_utf8(dst).unwrap());
        }
        3.. => match spans[0] {
            0 => None,
            1 => Some(Phase::Parse),
            2 => Some(Phase::Resolution),
            3 => Some(Phase::Runtime),
            _ => unreachable!(),
        },
        _ => unreachable!(),
    };
    let spans = &mut spans[..n as usize];
    let need = t262_retain(source.as_bytes(), spans, &mut []).unwrap();
    assert!(need >= 0);
    let mut data = vec![0; need as usize];
    if need > 0 {
        assert_eq!(
            t262_retain(source.as_bytes(), spans, &mut data).unwrap(),
            need
        );
    }
    let published = std::str::from_utf8(&data).unwrap();
    let text = |r: &[u32]| &published[r[1] as usize..r[2] as usize];
    let mut m = Meta::default();
    m.negative = phase.map(|phase| Negative {
        phase,
        name: text(&spans).into(),
    });
    for r in spans[3..n as usize].chunks_exact(3) {
        let list = match r[0] {
            1 => &mut m.includes,
            2 => &mut m.flags,
            3 => &mut m.features,
            _ => unreachable!(),
        };
        list.push(text(r).into());
    }
    Ok(m)
}

pub fn opens_strict(text: &str) -> bool {
    if text.len() > PAGE {
        return paged(text, PAGE, true).unwrap().1;
    }
    crate::ffi::t262_opens_strict(text.as_bytes()).unwrap()
}

// A request has an absolute byte cursor and up to 16 bytes of lookahead.
// Scanning and item publication can each advance across any number of loans.
const PAGE: usize = 1 << 20;
pub(crate) fn paged(source: &str, width: usize, strict: bool) -> Result<(Meta, bool), String> {
    use crate::ffi::*;
    let mut r = T262Reader {
        stop: source.len() as u64,
        mode: if strict { 20 } else { 0 },
        ..Default::default()
    };
    let mut m = Meta::default();
    let span = |a: u64, b: u64| &source[a as usize..b as usize];
    loop {
        let off = r.pos as usize;
        let rest = &source.as_bytes()[off..r.stop as usize];
        let page = &rest[..rest.len().min(width + 16)];
        let cut = rest.len().min(width) as u32;
        match t262_page(&mut r, page, cut).unwrap() {
            1 => continue,
            2 => {
                let list = match r.part {
                    1 => &mut m.includes,
                    2 => &mut m.flags,
                    3 => &mut m.features,
                    _ => unreachable!(),
                };
                list.push(span(r.lo, r.hi).to_string());
            }
            status @ (0 | 3) => {
                if r.phase != 0 {
                    let phase = match r.phase {
                        1 => Phase::Parse,
                        2 => Phase::Resolution,
                        3 => Phase::Runtime,
                        _ => unreachable!(),
                    };
                    m.negative = Some(Negative {
                        phase,
                        name: span(r.name_lo, r.name_hi).into(),
                    });
                }
                return Ok((m, status == 3));
            }
            -4 => {
                let mut input = span(r.phase_lo, r.phase_hi);
                let mut out = String::new();
                loop {
                    let size = input.floor_char_boundary(width.clamp(4, 4096).min(input.len()));
                    let (piece, rest) = input.split_at(size);
                    let mut d = vec![0; piece.len() * 10 + 64];
                    let n =
                        t262_phase_page(piece.as_bytes(), out.is_empty(), rest.is_empty(), &mut d)
                            .unwrap();
                    out.push_str(std::str::from_utf8(&d[..n as usize]).unwrap());
                    if rest.is_empty() {
                        return Err(out);
                    }
                    input = rest;
                }
            }
            n => {
                let mut d = [0; 64];
                let size = t262_meta_error(n.into(), &[], &mut d).unwrap();
                return Err(std::str::from_utf8(&d[..size as usize]).unwrap().into());
            }
        }
    }
}

pub(crate) fn flag_in(flags: &[String], name: &str) -> bool {
    if flags.len() > PAGE
        || flags.iter().map(|s| s.len()).sum::<usize>() > PAGE
        || name.len() > PAGE
    {
        for item in flags {
            let (mut a, mut b) = (item.as_bytes(), name.as_bytes());
            loop {
                let x = a.len().min(PAGE);
                let y = b.len().min(PAGE);
                match crate::ffi::t262_flag_page(&a[..x], &b[..y], a.len() == x, b.len() == y)
                    .unwrap()
                {
                    0 => break,
                    1 => return true,
                    2 => {
                        a = &a[x..];
                        b = &b[y..];
                    }
                    _ => unreachable!(),
                }
            }
        }
        return false;
    }
    let mut data = Vec::new();
    let mut ends = Vec::new();
    for item in flags {
        data.extend_from_slice(item.as_bytes());
        ends.push(u32::try_from(data.len()).unwrap());
    }
    crate::ffi::t262_lookup(&data, &ends, name.as_bytes()).unwrap() < ends.len() as u32
}
