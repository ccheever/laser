// Feed the original private grouping loop genuine occurrence addresses,
// including repeated child sites and a superseding parent.
fn check_groups() -> usize {
    let ids=["a","b","é"];
    let mut r=rows(&ids,3);
    let mut bytes=Vec::new();
    let mut ends=Vec::new();
    let mut sites=Vec::new();
    for (i,id) in ids.iter().enumerate() {
        let address=r.address(id);
        bytes.extend(address.as_bytes());
        ends.push(bytes.len() as u32);
        sites.push(format!("{address}/root"));
        for k in 0..2 {
            let mut child=rows(&[],0);
            child.path=format!("{address}/{k}");
            sites.push(format!("{}:1:a/x",child.path));
            sites.push(format!("{}:1:a/y",child.path));
            r.kept[i].nested.push(Nested{rows: child});
        }
    }
    let mut seed=0x323cb106u32;
    let mut count=0;
    for i in 0..4096 {
        let mut p=patch();
        if i%3==0 {p.kept.push(("a".into(),None));}
        let mut inputs=Vec::new();
        let mut words=Vec::new();
        for _ in 0..i%16 {
            seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let name=seed as usize%sites.len();
            let site=&sites[name];
            let j=native::cp_rows_holding(&bytes,&ends,site.as_bytes()).unwrap().checked_sub(1).unwrap();
            let paths: Vec<u8>=r.kept[j as usize].nested.iter().map(|n|
                u8::from(native::cp_rows_under(n.rows.path.as_bytes(),site.as_bytes(),58).unwrap())).collect();
            let child=native::cp_rows_remake_at(true,i%3==0 && j==0,&paths).unwrap()-1;
            words.extend([j,child as u32,name as u32]);
            inputs.push(site.clone());
        }
        let mut out=vec![0;2+4*inputs.len()];
        let n=native::cp_rows_groups(&words,&mut out).unwrap() as usize;
        assert!(n>=2);
        let mut rest=out[2..n].iter().map(|&v|v as usize);
        let first:Vec<String>=rest.by_ref().take(out[0] as usize).map(|j|ids[j].into()).collect();
        let mut groups=Vec::new();
        for _ in 0..out[1] {
            let id=ids[rest.next().unwrap()].to_owned();
            let k=rest.next().unwrap();
            let len=rest.next().unwrap();
            let sub=rest.by_ref().take(len).map(|j|inputs[j].clone()).collect::<Vec<_>>();
            groups.push((id,k,sub));
        }
        assert!(rest.next().is_none());
        assert!(matches!(r.original_groups(&p,&inputs,first,groups),Ok(true)),"{inputs:?}");
        count+=1;
    }
    count
}
