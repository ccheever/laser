    let mut ranges=vec![0;2*names.len()];
    let mut sequence=vec![0;names.len()];
    let n=ab_bridge::ab_schedule(&text,&spans[..names.len()*3],&mut ranges,&mut sequence,&mut vec![0;names.len()]).unwrap();
    let named=sequence[..n as usize].iter().map(|&i|{
        let j=i as usize*2;
        std::str::from_utf8(&text[ranges[j]as usize..ranges[j+1]as usize]).unwrap()
    }).collect::<Vec<_>>();
