// Use the same validated strings and ABI as publication. Measure fresh
// drafts separately from a reusable buffer, including copies on return.
fn patch_rust(f: &[&str]) -> String {
    wire_cold_patch(f[0].into(),f[1]=="1",f[2]=="1",f[3],f[4],f[5],f[6]).unwrap()
}
fn patch_bytes(f:&[&str], dst:&mut [u8], key:&mut [u8], tmp:&mut [u8])->usize {
    usize::try_from(k::web_transaction_wire_cold_patch(
        f[0].as_bytes(),f[1]=="1",f[2]=="1",f[3].as_bytes(),f[4].as_bytes(),
        f[5].as_bytes(),f[6].as_bytes(),dst,key,tmp
    ).unwrap()).unwrap()
}
fn patch_owned(f:&[&str])->String {
    let size=f[0].len()+4096;
    let mut dst=vec![0;size];
    let n=patch_bytes(f,&mut dst,&mut vec![0;size],&mut vec![0;size]);
    dst.truncate(n);
    String::from_utf8(dst).unwrap()
}
fn patch_sample<T>(cases:&[Vec<&str>],mut writer:impl FnMut(&[&str])->T)->u128 {
    let start=Instant::now();
    for _ in 0..100 {
        for f in cases { black_box(writer(black_box(f))); }
    }
    start.elapsed().as_nanos()
}
fn patch_bench(){
    let cases:Vec<Vec<_>>=include_str!(env!("PATCH")).lines()
        .map(|s|s.split('\t').collect::<Vec<_>>()).filter(|f|wire_cold_patch(
            f[0].into(),f[1]=="1",f[2]=="1",f[3],f[4],f[5],f[6]).is_ok()).collect();
    let size=cases.iter().map(|f|f[0].len()).max().unwrap()+4096;
    let (mut dst,mut key,mut tmp)=(vec![0;size],vec![0;size],vec![0;size]);
    let mut capacity=0;
    for f in &cases {
        let a=patch_rust(f);
        let b=patch_owned(f);
        let n=patch_bytes(f,&mut dst,&mut key,&mut tmp);
        assert_eq!(a,b);
        assert_eq!(a.as_bytes(),&dst[..n]);
        capacity=capacity.max(a.capacity());
    }
    println!("cold-patch {} calls, peak K reserved {} bytes, largest returned Rust capacity {} bytes",
        100*cases.len(),size*3,capacity);
    let mut reused=|f:&[&str]|patch_bytes(f,&mut dst,&mut key,&mut tmp);
    black_box(patch_sample(&cases,patch_rust));
    black_box(patch_sample(&cases,patch_owned));
    black_box(patch_sample(&cases,&mut reused));
    println!("first rust_ns k_ns noise_rust_ns reuse_k_ns");
    for i in 0..8 {
        let (order,a,b)=if i%2==0{
            ("rust",patch_sample(&cases,patch_rust),patch_sample(&cases,patch_owned))
        }else{
            let b=patch_sample(&cases,patch_owned);
            ("k",patch_sample(&cases,patch_rust),b)
        };
        println!("{order} {a} {b} {} {}",patch_sample(&cases,patch_rust),patch_sample(&cases,&mut reused));
    }
}
