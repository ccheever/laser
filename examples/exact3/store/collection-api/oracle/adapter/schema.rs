    pub(crate) fn ca_spec(&self)->crate::transport::Spec{
        let mut data=crate::transport::Spec::new(0);data.push(self.collections.len() as u32);
        for c in self.collections {
            data.extend([c.id,c.holding as u32,c.shape,c.version,u32::try_from(c.prefix_len).unwrap_or(u32::MAX),c.fields.len() as u32]);
            for f in c.fields {
                data.extend([f.number, f.scalar as u32+1, f.nullable as u32, f.apart.is_some() as u32]);
            }
            data.push(c.primary.len() as u32);
            data.extend_from_slice(c.primary);
            data.push(c.order.len() as u32);
            for p in c.order {data.extend([p.field,p.descending as u32]);}
        }
        data.push(self.sources.len() as u32);
        for s in self.sources {data.extend([s.id,s.collections.len() as u32]);data.extend_from_slice(s.collections);}
        data
    }
    fn validate_owners(&self, allow_local:bool)->Result<(),DescriptorError>{
        use DescriptorError::*;
        let data=self.ca_spec();
        let mut h=vec![0;data.len()*3+32];
        let result=ca_boundary::ffi::ca_validate_schema(&data,allow_local,&mut h).unwrap();
        let [a,b,c]=[h[2] as u32,h[3] as u32,h[4] as u32];
        Err(match result {
            0=>return Ok(()),
            101=>DuplicateSource(a),
            102=>DuplicateCollection(a),
            103=>DuplicateField(a,b),
            104=>MissingField(a,b),
            105=>NullableProjection(a,b),
            106=>ApartField(a,b),
            107=>ApartCount(a),
            108=>EmptyPrimary(a),
            109=>InvalidPrefix(a),
            110=>UnknownCollection(a,b),
            111=>DuplicateOwner(a,b,c),
            112=>MissingOwner(a),
            _=>panic!("boundary status {result}")
        })
    }
}
