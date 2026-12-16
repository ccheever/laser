pub(super) fn targets(names:Vec<String>)->Vec<String> {
    let mut text=vec![];
    let spans:Vec<_>=names.iter().map(|s|put(&mut text,s)).collect();
    let mut dst=vec![0;names.len()];
    let n=lo_dispatch_targets(&text,&spans,&mut dst).unwrap();
    hit("targets");
    dst[..n as usize].iter().map(|&i|names[i as usize].clone()).collect()
}
