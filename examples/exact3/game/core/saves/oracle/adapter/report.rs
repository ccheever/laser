#[derive(Default)]
struct PackedReport {
    records: Vec<u64>,
    fields: Vec<u64>,
}
fn tags(fields: &[crate::data::Field]) -> Vec<u32> {
    fields.iter().map(|f| f.tag).collect()
}
fn other(fields: &[crate::data::Field], tag:u32) -> Option<usize> {
    let pos=crate::ks::gc_saves_field(&tags(fields),tag).unwrap() as usize;
    (pos<fields.len()).then_some(pos)
}
impl PackedReport {
    fn record(&mut self,id:u64,migrated:bool,changed:bool,removed:bool)->u32 {
        let flags=migrated as u32 | ((changed as u32)<<1) | ((removed as u32)<<2);
        let count=super::save_count(self.records.len()/6);
        self.records.extend([0;6]);
        let at=crate::ks::gd_change(&mut self.records,count,id,flags).unwrap();
        assert!(at<=count);
        self.records.truncate((count.max(at+1) as usize)*6);
        at
    }
    fn defaulted(&mut self,at:u32,found:bool) {
        assert!(crate::ks::gc_saves_defaulted(&mut self.records,at,found).unwrap());
    }
    fn field(&mut self,id:u64,tag:u32,changed:bool,defaulted:bool,removed:bool) {
        let flags=changed as u32 | ((defaulted as u32)<<1) | ((removed as u32)<<2);
        let count=super::save_count(self.fields.len()/5);
        self.fields.extend([0;5]);
        let r=crate::ks::gd_field_change(&mut self.fields,count,id,tag,flags).unwrap();
        assert_eq!(r.code,0);
        self.fields.truncate(r.fields as usize*5);
    }
    fn added(&mut self,id:u64,old:&[crate::data::Field],supplied:&[crate::data::Field],now:&[crate::data::Field])->bool {
        let count=super::save_count(self.fields.len()/5);
        self.fields.resize(self.fields.len()+now.len()*5,0);
        let mut found=[0];
        let r=crate::ks::gd_added(&mut self.fields,count,id,&tags(old),&tags(supplied),&tags(now),&mut found).unwrap();
        assert_eq!(r.code,0);
        self.fields.truncate(r.fields as usize*5);
        found[0]!=0
    }
    fn removed(&mut self,id:u64,old:&[crate::data::Field],scan:bool)->u64 {
        let count=super::save_count(self.fields.len()/5);
        self.fields.resize(self.fields.len()+old.len()*5,0);
        let mut nodes=vec![0;self.fields.len()/5*6];
        let r=crate::ks::gc_saves_removed(id,&tags(old),count,scan,&mut self.fields,&mut nodes).unwrap();
        assert_eq!(r.code,0);
        self.fields.truncate(r.fields as usize*5);
        r.work
    }
    fn publish(&self,out:&mut LoadReport) {
        out.records=self.records.chunks_exact(6).map(|r|crate::data::RecordChange{
            id:r[0],
            #[cfg(debug_assertions)]
            visited:r[1],
            migrated:r[2],changed:r[3],defaulted:r[4],removed:r[5]
        }).collect();
        out.fields=self.fields.chunks_exact(5).map(|r|crate::data::FieldChange{
            id:r[0],tag:u32::try_from(r[1]).unwrap(),changed:r[2],defaulted:r[3],removed:r[4]
        }).collect();
    }
}

pub(super) fn unpack_changes(mut records:Vec<u64>,nr:u32,nf:u32)->LoadReport {
    let fields=records.split_off(nr as usize*6);
    assert_eq!(fields.len(),nf as usize*5);
    let mut report=LoadReport::default();
    PackedReport{records,fields}.publish(&mut report);
    report
}
