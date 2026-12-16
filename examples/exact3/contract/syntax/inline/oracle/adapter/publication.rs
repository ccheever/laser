// Tree decoding uses normalize's generated field conversions. The field
// handles themselves come from the shared K document lease.
pub(crate) fn publish(input:&[u64], id:u64)->Expanded {
    assert_eq!(input.get(usize::try_from(id).unwrap()),Some(&115));
    let mut n=input.len().max(256);
    loop {
        let mut counts=[0;5];
        let mut a=input.to_vec();
        a.resize(n.saturating_mul(3).min(super::WORD_LIMIT),0);
        let mut d=Output{rows:vec![0;n],cells:vec![0;n],ranges:vec![0;n.saturating_mul(2).min(super::WORD_LIMIT)],edges:vec![0;n],bytes:vec![0;n]};
        let mut kinds=vec![0;n];
        let root=inline_ffi::cs_in_publish(id.try_into().unwrap(),&mut a,&mut counts,&mut d.rows,
            &mut d.cells,&mut d.ranges,&mut kinds,&mut d.edges,&mut d.bytes).unwrap();
        if root==u32::MAX {
            assert_eq!(counts,[0;5]);
            n=super::grow_loan(n);
            continue;
        }
        let [nr,nc,ng,ne,nb]=counts.map(|x|x as usize);
        d.rows.truncate(nr*4); d.cells.truncate(nc);
        d.ranges.truncate(ng*2); kinds.truncate(ng);
        d.edges.truncate(ne); d.bytes.truncate(nb);
        let mut handles=[0;13];
        let component=inline_ffi::cs_in_read(root,&d.rows,&d.cells,&d.ranges,&kinds,&d.edges,&d.bytes,&mut handles).unwrap();
        assert_ne!(component,u32::MAX);
        assert_eq!(component,handles[0]);
        let h=handles.map(u64::from);
        return Expanded {
            root:Wire::read(&d,h[0]),thunks:Wire::read(&d,h[1]),owners:Wire::read(&d,h[2]),
            instances:Wire::read(&d,h[3]),body_instances:Wire::read(&d,h[4]),
            state_instances:Wire::read(&d,h[5]),action_instances:Wire::read(&d,h[6]),
            curried_args:Wire::read(&d,h[7]),region_instances:Wire::read(&d,h[8]),
            owned:Wire::read(&d,h[9]),requests:Wire::read(&d,h[10]),
            early:d.edges[d.range(h[11])].iter().map(|&p|Wire::read(&d,d.row(p.into(),180).1[0])).collect(),
            unexpanded:Vec::<String>::read(&d,h[12]).into_iter().collect(),
        }
    }
}
impl Wire for BTreeMap<u32,u32>{
    fn write(&self,w:&mut Input)->u64{self.iter().map(|(&k,&v)|(k,v)).collect::<Vec<_>>().write(w)}
    fn read(d:&Output,id:u64)->Self{Vec::<(u32,u32)>::read(d,id).into_iter().collect()}
}
