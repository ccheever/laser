fn verdict(lines: &[String], rust: Option<&[String]>) -> (Verdict, Option<String>) {
    let mut text = String::new();
    let mut ends = Vec::new();
    for line in lines.iter().chain(rust.unwrap_or_default()) {
        text.push_str(line);
        ends.push(text.len().try_into().unwrap());
    }
    let mut left = vec![0; text.len()];
    let mut comp = vec![0; text.len()];
    let mut other = vec![0; text.len()];
    let mut info = [0; 5];
    let status = crate::dt_ffi::dt_exp_verdict(text.as_bytes(),&ends,lines.len().try_into().unwrap(),
        rust.is_some(), &mut left, &mut comp, &mut other, &mut info).unwrap();
    let sub = |v:u64| text[(v>>32) as usize..v as u32 as usize].to_owned();
    let collect = |spans:&[u64],n:u64| spans[..n as usize].iter().copied().map(sub).collect();
    let result = match status {
        0 => Verdict::Agree,
        1 => Verdict::ExpandError(sub(info[3])),
        2 | 3 => Verdict::Diverge {
            at:info[0] as usize,
            flat:collect(if status==2 {&left} else {&other},info[1]),
            comp:collect(&comp,info[2]),
        },
        4 => Verdict::Structure(sub(info[3])),
        _ => unreachable!(),
    };
    (result,(info[4]!=0).then(||sub(info[4])))
}
