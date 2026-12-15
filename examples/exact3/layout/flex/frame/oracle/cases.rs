#[test]
fn edge_inputs(){
    let save=|b:&[u8],at:usize,item:bool|{
        let mut d=vec![item as u32,at as u32];
        d.extend(b.iter().copied().map(u32::from));
        let q=reference(b,at,item);
        f_save(10,&d,q.as_ref().map_or(&[0][..],|v|v.as_slice()));
    };
    let data=include_bytes!("../tests/share-edges.tsv");
    for (j,chunk) in data.chunks(512).enumerate(){
        f_save(12,&[(j*512)as u32,data.len()as u32],&chunk.iter().copied().map(u32::from).collect::<Vec<_>>());
    }
    for row in data.split_inclusive(|&b|b==10){
        let mut at=0;
        loop{
            save(row,at,at!=0);
            let Some(n)=row[at..].iter().position(|&b|b==9) else{break;};
            at+=n+1;
        }
    }
    grammar(save,4096);
    for s in ["0 A","1 a","1 1 0 0 a 0 0","0 0 a A 0 0 0","","+3 -2147483648","4 3","-0 2","01 +2147483647\r\n","+0 0","0 -0",
        "-2147483648 +0 +ffFFffff 7FA12345 -1 1 0","-1 0 a A 0 0 0","0 1 F f 0 0 +0",
        "0 0 0 0 0 0 2147483648","0 0 0 0 0 0 -2147483649","0 0 0 0 0 0 -2147483648\r\n"]{
        for item in [true,false]{save(s.as_bytes(),0,item);save(s.as_bytes(),s.len()+1,item);}
    }
    for phase in [0,1]{
        for x in [vec![],vec![1],vec![1,2],vec![1,2,3],vec![1,3],vec![2,2]]{
            let mut input=vec![phase,5,2,1,2];
            input.extend(&x);
            let diff=x!=[1,2];
            f_save(11,&input,&[u32::from(phase==0&&!diff),5+u32::from(diff)]);
        }
    }
    for n in 0..3{for m in 0..3{f_save(14,&[n,m],&[u32::from(n==0&&m==1)]);}}
}
