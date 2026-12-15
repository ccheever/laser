fn main(){
    let mut totals=[[0u32;4];2];
    let mut visit=|data:&[u8],at:usize,item:bool|{
        let mut q=[0xf00d;17];
        let answer=reference(data,at,item);
        let result=flex_k::fx_edges_read(data,at as u32,item as u32,&mut q);
        if result.is_err()||answer.map_or(q[0]!=0,|expected|q!=expected){
            panic!("mismatch on {data:?} at {at}, item={item}, expected {answer:?}, got {result:?} {q:?}");
        }
        totals[item as usize][q[0]as usize]+=1;
    };
    grammar(&mut visit,1_000_000);
    for item in [false,true]{
        for c in 0..=255{
            let mut d=if item{b"0 0 0 0 0 0 0 ".to_vec()}else{b"1 ".to_vec()};
            d.push(c);
            visit(&d,0,item);
        }
        let mut d=vec![b'0';1_000_000];
        d.extend_from_slice(if item{b" 1 1 1 1 1 1"}else{b" -2147483648"});
        visit(&d,0,item);
        visit(&d,d.len()+1,item);
    }
    for t in totals{
        assert!(t.iter().sum::<u32>()>=1_000_000&&t[..3].iter().all(|n|*n!=0));
    }
    println!("{totals:?}");
}
