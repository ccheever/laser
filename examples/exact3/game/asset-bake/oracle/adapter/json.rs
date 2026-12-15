pub(crate) use crate::gltf_document::parse;
pub(crate) type Result<T>=std::result::Result<T,&'static str>;
#[derive(Debug)]
pub(crate) struct Json(pub Vec<u32>,pub Vec<u8>);

#[derive(Clone,Copy,Debug)]
pub(crate) struct Node<'a>(&'a Json,u32);
impl Json{
    pub fn get(&self,key:&str)->Node<'_>{Node(self,6).get(key)}
}
impl<'a> Node<'a>{
    pub fn get(&self,key:&str)->Self{
        Self(self.0,ab_bridge::ab_member(&self.0.0,&self.0.1,self.1,key.as_bytes()).unwrap())
    }
    fn elements(&self,optional:bool)->Result<Vec<Self>>{
        let read=|dst:&mut[u32]|ab_bridge::ab_children(&self.0.0,self.1,optional,dst).unwrap();
        let count=read(&mut []);
        if count==u32::MAX{return Err("expected an array");}
        let mut entries=vec![0;count as usize];
        assert_eq!(read(&mut entries),count);
        Ok(entries.into_iter().map(|i|Self(self.0,i)).collect())
    }
    pub fn list(&self)->Result<Vec<Self>>{self.elements(false)}
    pub fn optional_list(&self)->Result<Vec<Self>>{self.elements(true)}
    fn scalar(&self,kind:u32)->Result<[u32;2]>{
        let mut result=[0;2];
        match ab_bridge::ab_scalar(&self.0.0,self.1,kind,&mut result).unwrap(){
            0=>Ok(result),
            9=>Err("expected a finite float"),
            c=>Err(crate::gltf_document::MESSAGES[c as usize]),
        }
    }
    pub fn text(&self)->Result<&'a str>{
        let [a,b]=self.scalar(1)?;
        Ok(std::str::from_utf8(&self.0.1[a as usize..b as usize]).unwrap())
    }
    pub fn index(&self)->Result<usize>{Ok(self.scalar(2)?[0]as usize)}
    pub fn float(&self)->Result<f32>{Ok(f32::from_bits(self.scalar(4)?[0]))}
    pub fn absent(&self)->bool{self.scalar(0).unwrap()[0]==0}
}
