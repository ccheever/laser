fn publish(r:&[u32;64],expected:&[u32;16]){
    let mut data=[0;256];
    for (v,b) in r.iter().zip(data.chunks_exact_mut(4)){b.copy_from_slice(&v.to_le_bytes())}
    let mut d=[0;16];
    assert!(lb_native::lb_cost_call(&data,&mut d).unwrap());
    assert_eq!(&d,expected);
    eprintln!("lb-cost checked");
}
