pub fn seed_of(name:&str)->u64 {
    dt_ffi::dt_seed_of(name.as_bytes()).unwrap()
}

fn dt_pack(lines:&[String])->(String,Vec<u32>) {
    let mut bytes=String::new();
    let ends=lines.iter().map(|line| {
        bytes.push_str(line);
        bytes.len().try_into().unwrap()
    }).collect();
    (bytes,ends)
}

fn strip_lifted_component_lines(lines:Vec<String>)->Vec<String> {
    lines.into_iter().filter_map(|mut line| {
        let span=dt_ffi::dt_compare_project(line.as_bytes()).unwrap();
        if span==u64::MAX {return None}
        line.replace_range((span>>32) as usize..(span as u32) as usize,"");
        Some(line)
    }).collect()
}

fn chunks(lines:&[String])->Vec<&[String]> {
    let (text,ends)=dt_pack(lines);
    let mut starts=vec![0;lines.len()+1];
    let n=dt_ffi::dt_chunks(text.as_bytes(),&ends,&mut starts).unwrap() as usize;
    starts[n]=lines.len().try_into().unwrap();
    starts[..=n].windows(2).map(|w|&lines[w[0] as usize..w[1] as usize]).collect()
}

pub fn omitted_at(lines:&[String],at:usize)->bool {
    let (text,ends)=dt_pack(lines);
    dt_ffi::dt_omitted_at(text.as_bytes(),&ends,at as u64,&mut [0;3]).unwrap()
}

fn dt_flat(text:&str,ends:&[u32])->Vec<u64> {
    let n=dt_ffi::dt_compare_flatten(text.as_bytes(),ends,&mut []).unwrap();
    let mut spans=vec![0;n as usize];
    dt_ffi::dt_compare_flatten(text.as_bytes(),ends,&mut spans).unwrap();
    spans
}

fn compare(rust:Vec<String>,lean_raw:Vec<String>)->Verdict {
    let (r,re)=dt_pack(&rust);
    let (l,le)=dt_pack(&lean_raw);
    let left=dt_flat(&r,&re);
    let right=dt_flat(&l,&le);
    let mut info=[0;4];
    let verdict=dt_ffi::dt_compare(r.as_bytes(),l.as_bytes(),&re,&le,&left,&right,&mut info).unwrap();
    match verdict {
        0=>Verdict::Agree,
        3=>{
            let lean=right.iter().map(|&s|l[(s>>32) as usize..s as u32 as usize].into()).collect();
            Verdict::Diverge{at:info[0] as usize,rust,lean,lean_raw}
        }
        5=>{
            let source=if info[1]==2 {&l} else {&r};
            let mut reason=source[info[2] as usize..info[3] as usize].to_owned();
            if matches!(info[1],3|4) {
                let mut suffix=vec![0;dt_ffi::dt_compare_suffix(&mut []).unwrap() as usize];
                dt_ffi::dt_compare_suffix(&mut suffix).unwrap();
                reason.push_str(std::str::from_utf8(&suffix).unwrap());
            }
            Verdict::Unsupported(reason)
        }
        _=>unreachable!()
    }
}
