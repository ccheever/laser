//! Thin conversion of the planner's tuple winners into handles.
use super::*;
use laser_forma as k;
use std::rc::Rc;

pub(super) type Colour=(String,String,Option<String>);
pub(super) type Seen=Result<Colour,String>;

pub(super) struct Packet{
    bytes:Vec<u8>,
    handles:Vec<[u32;2]>,
}
fn field(b:&mut Vec<u8>,text:&str)->u32{
    let at=b.len().try_into().unwrap();
    u(b,text.len().try_into().unwrap());
    b.extend(text.as_bytes());
    at
}
impl Packet{
    pub(super) fn new(defs:&[Def],names:&BTreeMap<String,String>)->Rc<Self>{
        let mut bytes=vec![0;4];
        let handles=defs.iter().map(|d|{
            let start=bytes.len();
            bytes.resize(start+24,0);
            let file=field(&mut bytes,&d.file);
            let path=field(&mut bytes,&d.path);
            let ty=d.ty.as_ref().map_or(0,|t|field(&mut bytes,t));
            let value=bytes.len().try_into().unwrap();
            json_wire(&d.value,&mut bytes);
            let refused=d.refused.as_ref().map_or(0,|s|field(&mut bytes,s));
            for (j,n) in [u32::try_from(bytes.len()).unwrap(),file,path,ty,value,refused].into_iter().enumerate(){
                let at=start+j*4;
                bytes[at..at+4].copy_from_slice(&n.to_le_bytes());
            }
            let name=names.get(&d.path).map_or(0,|n|field(&mut bytes,n));
            [start.try_into().unwrap(),name]
        }).collect();
        Rc::new(Packet{bytes,handles})
    }
}

struct TypeLoan{
    types:Vec<u32>,walk:Vec<u32>,tmp:Vec<u8>
}
pub(super) struct Resolve{
    packet:Rc<Packet>,w:Vec<u32>,loan:RefCell<TypeLoan>,
    cache:Vec<u32>,pool:Vec<u8>,
}
impl Resolve{
    pub(super) fn borrow(packet:Rc<Packet>,winners:&BTreeMap<&str,usize>)->Self{
        let w=winners.values().flat_map(|&i|packet.handles[i]).collect();
        let loan=TypeLoan{types:vec![0;winners.len()],walk:vec![0;winners.len()],tmp:vec![0;256]};
        Self{packet,w,loan:RefCell::new(loan),cache:vec![0;winners.len()],pool:vec![0;256]}
    }
    pub(super) fn type_of(&self,path:&str)->Option<String>{
        let TypeLoan{types,walk,tmp}=&mut *self.loan.borrow_mut();
        let s=&self.packet.bytes;
        loop{
            let n=k::forma_dtcg_type(s,&self.w,path.as_bytes(),types,walk,tmp).unwrap();
            if n!=u32::MAX{return (n!=0).then(||text_at(s,n as usize))}
            tmp.resize(tmp.len().checked_mul(2).unwrap(),0);
        }
    }
    pub(super) fn raw(&self,path:&str,_visiting:&mut BTreeSet<String>)->Result<Value,String>{
        let TypeLoan{types,walk,tmp}=&mut *self.loan.borrow_mut();
        let mut room=512usize;
        crate::budget::import_loan(|state|loop{
            let mut out=vec![0;room];
            let n=k::forma_dtcg_raw(&self.packet.bytes,&self.w,path.as_bytes(),types,walk,
                &mut vec![0;room/4],&mut vec![0;room/4],state,tmp,&mut vec![0;room],&mut out).unwrap();
            if n==u32::MAX{
                room=room.checked_mul(2).unwrap();
                if tmp.len()<room{tmp.resize(room,0)}
                continue
            }
            return match word(&out,0){
                0=>Ok(super::super::json_at(&out,&mut 4)),
                1=>Err(String::from_utf8(out[4..n as usize].to_vec()).unwrap()),
                _=>unreachable!(),
            }
        })
    }
    pub(super) fn seen(&mut self,path:&str,_visiting:&mut BTreeSet<String>)->Seen{
        let mut answers=vec![];
        let mut room=256usize;
        loop{
            let mut out=vec![0;room];
            let n=crate::budget::import_loan(|state|
                k::forma_dtcg_seen(&self.packet.bytes,&self.w,path.as_bytes(),&answers,&mut self.cache,
                    &mut self.pool,&mut vec![0;room/4],&mut vec![0;room/4],state,
                    &mut vec![0;room],&mut vec![0;room],&mut vec![0;room],&mut out).unwrap()
            );
            if n==u32::MAX{
                room=room.checked_mul(2).unwrap();
                continue
            }
            if n==u32::MAX-1{
                self.pool.resize(self.pool.len().checked_mul(2).unwrap(),0);
                continue
            }
            match word(&out,0){
                0=>{
                    let a=text_at(&out,4);
                    let b=text_at(&out,8+a.len());
                    let at=12+a.len()+b.len();
                    let len=word(&out,at);
                    let target=(len!=0).then(||String::from_utf8(out[at+4..at+3+len].to_vec()).unwrap());
                    return Ok((a,b,target))
                }
                1=>return Err(String::from_utf8(out[4..n as usize].to_vec()).unwrap()),
                2=>match super::super::colour_literal(std::str::from_utf8(&out[4..n as usize]).unwrap()){
                    Some(value)=>{
                        u(&mut answers,1+u32::try_from(value.len()).unwrap());
                        answers.extend(value.as_bytes());
                    }
                    None=>u(&mut answers,0),
                },
                _=>unreachable!(),
            }
        }
    }
}
