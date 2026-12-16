fn constant_dataset(plan:&Plan, code:Code)->Option<Checked<String>> {
    if dataset_reads_runtime(plan,code) {return None;}
    let value=crate::bindings::constant_value(plan,code)?;
    let raw=value.as_str()?.as_bytes();
    let mut decoded=vec![0;raw.len()];
    let mut spans=vec![0;32];
    loop {
        let n=dataset_k::web_dataset_pairs(raw,&mut decoded,&mut spans).unwrap();
        if n == -9 {return None;}
        if n == -1 {
            spans.resize(dataset_k::grow(spans.len()),0);
            continue;
        }
        let fields=spans[..4*usize::try_from(n).unwrap()].chunks_exact(2).map(|range| {
            let bytes=&decoded[range[0] as usize..(range[0]+range[1]) as usize];
            known(Value::str(std::str::from_utf8(bytes).unwrap())).unwrap()
        });
        return Some(lower(plan,fields.collect()).map(|value|value.js));
    }
}

