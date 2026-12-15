use super::*;
use std::io::Write;
pub trait Encode{fn push_fields(&self,dst:&mut Vec<u8>);}
impl Encode for Entity{
    fn push_fields(&self,d:&mut Vec<u8>){
        d.extend(self.index.to_le_bytes());
        d.extend(self.generation.to_le_bytes());
    }
}
impl Encode for Near{
    fn push_fields(&self,d:&mut Vec<u8>){
        self.entity.push_fields(d);
        d.extend(self.distance.to_le_bytes());
    }
}
impl Encode for Hit{
    fn push_fields(&self,d:&mut Vec<u8>){
        self.entity.push_fields(d);
        for v in [self.distance,self.point.x,self.point.y,self.point.z,self.normal.x,self.normal.y,self.normal.z]{
            d.extend(v.to_le_bytes());
        }
    }
}
impl<T:Encode> Encode for Vec<T>{fn push_fields(&self,d:&mut Vec<u8>){for v in self{v.push_fields(d);}}}
impl<T:Encode> Encode for Option<T>{fn push_fields(&self,d:&mut Vec<u8>){if let Some(v)=self{v.push_fields(d);}}}
fn encode<T:Encode>(rows:&[T])->Vec<u8>{
    let mut bytes=vec![];
    for row in rows{
        let mut fields=vec![];
        row.push_fields(&mut fields);
        bytes.extend((u32::try_from(fields.len()).unwrap()).to_le_bytes());
        bytes.extend(fields);
    }
    bytes
}
fn trace()->std::fs::File{
    let name=std::thread::current().name().unwrap().replace("::","-");
    std::fs::OpenOptions::new().append(true).create(true).open(name).unwrap()
}
pub fn compare<T:Encode>(a:&[T],b:&[T],first:Option<usize>,cost:Option<(u64,u64)>){
    let (alone,batch)=cost.unwrap_or_default();
    let result=if let Some(index)=first{u32::try_from(index).unwrap()+1}else if a.len()!=b.len(){u32::MAX-2}
        else if cost.is_some()&&batch>=alone{u32::MAX-1}else{0};
    let (a,b)=(encode(a),encode(b));
    #[cfg(law_abi)]
    assert_eq!(crate::law_k::game_space_compare_answers(&a,&b,alone,batch,cost.is_some()).unwrap(),result);
    let mut f=trace();
    f.write_all(&[u8::from(cost.is_some())]).unwrap();
    for x in [alone,batch]{f.write_all(&x.to_le_bytes()).unwrap();}
    for x in [result,u32::try_from(a.len()).unwrap(),u32::try_from(b.len()).unwrap()]{f.write_all(&x.to_le_bytes()).unwrap();}
    f.write_all(&a).unwrap();f.write_all(&b).unwrap();
}
pub fn fallback(sparse:bool,cells:u64){
    #[cfg(law_abi)]
    assert!(crate::law_k::game_space_expected_fallback(sparse,cells).unwrap());
    let mut f=trace();
    f.write_all(&[2,u8::from(sparse)]).unwrap();
    f.write_all(&cells.to_le_bytes()).unwrap();
}
