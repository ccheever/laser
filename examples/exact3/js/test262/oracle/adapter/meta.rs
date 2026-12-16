pub fn parse(source: &str) -> Result<Meta, String> {
    use crate::ffi::*;
    let mut spans = vec![0; 96];
    let n = loop {
        let n = t262_parse(source.as_bytes(), &mut spans).unwrap();
        if n != -6 { break n; }
        spans.resize(spans.len()*2, 0);
    };
    let text = |r:&[u32]| &source[r[1] as usize..r[2] as usize];
    let phase = match n {
        -1 => return Err("no metadata block".into()),
        -2 => return Err("unterminated metadata block".into()),
        -3 => return Err("negative phase None".into()),
        -4 => return Err(format!("negative phase {:?}",Some(text(&spans)))),
        -5 => return Err("negative without a type".into()),
        3.. => match spans[0] {
            0 => None,
            1 => Some(Phase::Parse),
            2 => Some(Phase::Resolution),
            3 => Some(Phase::Runtime),
            _ => unreachable!()
        },
        _ => unreachable!(),
    };
    let mut m=Meta::default();
    m.negative=phase.map(|phase| Negative{phase,name:text(&spans).into()});
    for r in spans[3..n as usize].chunks_exact(3) {
        let list=match r[0] {
            1=>&mut m.includes,
            2=>&mut m.flags,
            3=>&mut m.features,
            _=>unreachable!(),
        };
        list.push(text(r).into());
    }
    Ok(m)
}

pub fn opens_strict(text:&str)->bool {
    crate::ffi::t262_opens_strict(text.as_bytes()).unwrap()
}
