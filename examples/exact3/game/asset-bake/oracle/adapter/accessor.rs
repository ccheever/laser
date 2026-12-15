use crate::gltf_json::{Json,Result};
use crate::gltf_document::MESSAGES;

#[derive(Clone,Copy)]
pub(crate) struct Accessor<'a> {
    bin: &'a [u8],
    d: [u32;14],
    pub count: usize,
    pub components: usize,
    pub kind: usize,
    pub normalized: bool,
}

impl<'a> Accessor<'a> {
    pub fn read(json:&Json, bin:&'a [u8], i:usize) -> Result<Self> {
        let Json::Document(_,t,text) = json else { unreachable!() };
        let mut d=[0;14];
        let code=ab_bridge::ab_accessor(t,text,bin,i.try_into().unwrap(),&mut d).unwrap();
        if code!=0 {return Err(MESSAGES[code as usize]);}
        Ok(Self{bin,d,count:d[0] as usize,components:d[1] as usize,kind:d[2] as usize,normalized:d[3]!=0})
    }

    pub fn index(&self,i:usize)->u32{
        ab_bridge::ab_row_index(&self.d,self.bin,i.try_into().unwrap()).unwrap()
    }

    fn values(&self,i:usize,j:usize,vector:bool)->Result<[f32;4]>{
        let mut out=[0;4];
        let code=ab_bridge::ab_components(&self.d,self.bin,i.try_into().unwrap(),j.try_into().unwrap(),vector,&mut out).unwrap();
        if code!=0 {return Err(MESSAGES[code as usize]);}
        Ok(out.map(f32::from_bits))
    }
    pub fn vector(&self,i:usize)->Result<[f32;4]>{self.values(i,0,true)}
    pub fn component(&self,i:usize,j:usize)->Result<f32>{self.values(i,j,false).map(|a|a[0])}
}
