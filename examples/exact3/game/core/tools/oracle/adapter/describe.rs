    pub fn describe(&self,registration:&Registration)->String {
        let lists=registration.lists().iter();
        let mut name="";
        let mut shape=None;
        let mut cap=vec![];
        let mut key=0;
        match &self.section {
            Section::Component(id)=>{
                key=*id;
                let columns=lists.flat_map(|l|l.columns);
                if let Some(column)=binding(columns.clone().map(|c|c.id),key).and_then(|i|columns.into_iter().nth(i)){
                    name=column.name;
                    shape=(column.kind)(64).shape();
                }
            }
            Section::Resource(id)=>{
                key=*id;
                let resources=lists.flat_map(|l|l.resources);
                if let Some(resource)=binding(resources.clone().map(|c|c.id),key).and_then(|i|resources.into_iter().nth(i)){
                    name=resource.name;
                    shape=Some((resource.shape)());
                }
            }
            Section::Capability(n)=>{
                cap.extend(u32::try_from(n.len()).unwrap().to_le_bytes());
                cap.extend(n.as_bytes());
            }
            _=>{}
        }
        let entity=self.entity.map_or(0,|e|u64::from(e.index)|(u64::from(e.generation)<<32));
        let (wire,names)=schema(shape.as_ref());
        let mut nodes=vec![0;wire.len().saturating_mul(8).min(u32::MAX as usize)];
        let (mut dst,mut temp)=(vec![0;128],vec![0;128]);
        loop {
            let n=ffi::gc_tools_description(section(&self.section),key,&cap,name.as_bytes(),&wire,&names,
                self.entity.is_some(),entity,&self.field,self.a.as_bytes(),self.b.as_bytes(),&mut nodes,&mut temp,&mut dst).unwrap();
            if n!=u32::MAX {return text(dst,n);}
            grow(&mut dst);
            grow(&mut temp);
        }
    }
}

fn binding(ids:impl Iterator<Item=u64>,id:u64)->Option<usize>{
    let pos=ffi::gc_tools_binding(&ids.collect::<Vec<_>>(),id).unwrap();
    (pos!=u32::MAX).then_some(pos as usize)
}
