mod equality {
    use crate::{Checked,Folded,Half,Length,Value,fold};
    fn put(dst:&mut Vec<u8>,v:u32){dst.extend(v.to_le_bytes())}
    fn text(dst:&mut Vec<u8>,s:&str){put(dst,u32::try_from(s.len()).unwrap());dst.extend(s.as_bytes())}
    // checker shape codec
    fn tokens(all:&[Checked])->Parts{
        let mut p=Parts::default();
        p.tag(u32::try_from(all.len()).unwrap());
        for t in all{
            p.word(&t.name);p.opt(&t.role);p.tag(t.kind as u32);
            for names in [&t.dials,&t.reads,&t.names,&t.bases,&t.pairs]{
                p.tag(u32::try_from(names.len()).unwrap());for name in names{p.word(name)}
            }
            p.tag(t.fixed as u32);
            p.tag(u32::try_from(t.by_tuple.selected.len()).unwrap());
            for pair in &t.by_tuple.selected{
                for pos in pair{p.tag(pos.map_or(0,|v|u32::try_from(v+1).unwrap()))}
            }
            p.tag(u32::try_from(t.by_tuple.reads.len()).unwrap());
            for (ids,names) in &t.by_tuple.reads{
                p.tag(u32::try_from(ids.len()).unwrap());for &id in ids{p.tag(id)}
                p.tag(u32::try_from(names.len()).unwrap());for name in names{p.word(name)}
            }
            p.tag(u32::try_from(t.by_tuple.at.len()).unwrap());p.shape.extend(&t.by_tuple.at);
            p.tag(u32::try_from(t.values.len()).unwrap());
            for v in &t.values{
                let val=Parts::loan(&Some(v.clone()));
                p.tag(u32::try_from(val.shape.len()).unwrap());
                p.shape.extend(val.shape);p.numbers.extend(val.numbers)
            }
        }
        p
    }
    fn same(a:Parts,b:Parts)->bool{
        laser_forma::forma_export_operands(&a.shape,&b.shape,&a.numbers,&b.numbers).unwrap()
    }
    pub(super) fn checked(a:&[Checked],b:&[Checked])->bool{same(tokens(a),tokens(b))}
    pub(super) fn value(a:&Value,b:&Value)->bool{same(Parts::loan(&Some(a.clone())),Parts::loan(&Some(b.clone())))}
}
