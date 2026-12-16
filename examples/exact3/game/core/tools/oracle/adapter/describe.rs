    pub fn describe(&self,registration:&Registration)->String {
        let lists=registration.lists().iter();
        let mut name="";
        let mut shape=None;
        let mut tag=0;
        match self.section {
            Section::Component(id)=>{
                tag=7;
                if let Some(column)=lists.flat_map(|l|l.columns).find(|c|c.id==id){
                    name=column.name;
                    shape=(column.kind)(64).shape();
                }
            }
            Section::Resource(id)=>{
                tag=8;
                if let Some(resource)=lists.flat_map(|l|l.resources).find(|r|r.id==id) {
                    name=resource.name;
                    shape=Some((resource.shape)());
                }
            }
            _=>{}
        }
        let entity=self.entity.map_or(0,|e|u64::from(e.index)|(u64::from(e.generation)<<32));
        let (wire,names)=schema(shape.as_ref());
        let mut nodes=vec![0;wire.len()*8];
        let mut dst=vec![0;128];
        loop {
            let n=ffi::gc_difference_describe(tag,format!("{:?}",self.section).as_bytes(),name.as_bytes(),&wire,&names,
                self.entity.is_some(),entity,&self.field,self.a.as_bytes(),self.b.as_bytes(),&mut nodes,&mut dst).unwrap();
            if n!=u32::MAX {return text(dst,n);}
            grow(&mut dst);
        }
    }
}
