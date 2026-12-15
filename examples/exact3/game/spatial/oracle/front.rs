fn main(){
    use std::io::Write;
    let mut out=std::io::BufWriter::new(std::io::stdout());
    let mut w=|v:u64|out.write_all(&v.to_le_bytes()).unwrap();
    for flags in 0..32 {
        let keep=Keep{select:flags&1!=0,cut:flags&2!=0,ties:flags&4!=0,by_near:flags&8!=0,exact:flags&16!=0};
        let k=if flags%3==0{1}else{4};
        let mut f=Front{k,max:144.,limit:144.,near:roomy(144.),..Front::default()};
        for j in 0..24u32{
            let i=(65-j*2)%17;
            let x=(i%7) as f32*2.;
            let item=Item{index:i,min:[x,0.,0.],max:[x+(i%3) as f32,1.,2.],sides:if keep.select{1}else{0}};
            let walked=u8::from(j==2);
            let exact=f.scan(&[item],false,keep,((|_,_|true),||walked));
            w(exact);w(f.bound(keep.select,keep.cut).to_bits());w(f.arrived.into());
            w(f.near.to_bits().into());
        }
        if !keep.cut{f.best.sort_unstable();f.best.truncate(k);}
        let mut v=Vec::new();
        if keep.select {f.chosen(|d,id|v.push((d,id)));}
        else {f.candidates(|id|v.push((0.,id)));}
        w(v.len() as u64);
        for (d,id) in v{w(d.to_bits());w(id.into());}
    }
}
