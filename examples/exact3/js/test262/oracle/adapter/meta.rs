pub fn parse(source: &str) -> Result<Meta, String> {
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
    crate::ffi::t262_opens_strict(text.as_bytes()).unwrap()
}
