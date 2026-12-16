include!(env!("BINDINGS"));
fn main() {
    let mut seed = 4921u64;
    let mut bytes = [0u8; 32];
    let mut dst = [0u8; 129];
    let mut count = 0;
    for i in 0..1_000_000 {
        for chunk in bytes.chunks_mut(8) {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            chunk.copy_from_slice(&seed.to_le_bytes());
        }
        let body=&bytes[..i%33];
        let expected=serde_json::to_vec(body).unwrap();
        let n=at_debug_body(body,&mut dst).unwrap() as usize;
        assert_eq!(&dst[..n],expected,"{i} {seed} {body:?}");
        // All missing/present combinations, including empty arrays.
        let ids=["list","row-1","row-2","title","save","error"];
        let mut answers=std::collections::BTreeMap::new();
        let mut loans:[Vec<u8>;6]=Default::default();
        for (j,id) in ids.iter().enumerate() {
            if i&(1<<j)==0 {continue}
            let value=if i%7==0 {vec![]} else {vec![format!("{j} ü \" {seed}")]};
            loans[j]=serde_json::to_vec(&value).unwrap();
            answers.insert(id,value);
        }
        let [a,b,c,d,f,g]=loans.each_ref().map(Vec::as_slice);
        let mut out=[0;512];
        let n=at_texts(a,b,c,d,f,g,&mut out).unwrap() as usize;
        assert_eq!(&out[..n],serde_json::to_vec(&answers).unwrap(),"{i} {seed}");
        count+=1;
    }
    println!("{count}");
}
