fn projected(op:u32,(tag,aux,bits,s):(u32,u32,u64,String))->Vec<u8>{
    let mut out=vec![0u8;s.len()+350];
    let n=laser_forma::forma_value(op,tag,aux,bits,s.as_bytes(),&mut out).unwrap();
    assert_ne!(n,u32::MAX);out.truncate(n as usize);out
}
impl Length {
    /// Serialized length.
    pub fn css(&self)->String{
        let (tag,bits,child)=projection_length(self);
        String::from_utf8(projected(40,(9,tag,bits,child))).unwrap()
    }
}
impl Value {
    /// K discriminant.
    pub fn kind(&self)->Kind{
        let tag=u32::from_le_bytes(projected(38,projection(self,false)).try_into().unwrap());
        [Kind::Color,Kind::Length,Kind::Number,Kind::BoxShadow,Kind::TextShadow,Kind::Duration,Kind::Easing,Kind::Type,Kind::Family][tag as usize]
    }
    /// Serialized value.
    pub fn css(&self)->String{
        String::from_utf8(projected(40,projection(self,true))).unwrap()
    }
    /// Borrow the selected colour.
    pub fn color(&self)->Option<&Folded>{
        if projected(39,projection(self,false))[0]==0{return None}
        let Self::Color(c)=self else{unreachable!()};Some(c)
    }
}
