#![allow(dead_code, unused_imports)]
include!("identity_source.rs");

const OLD: Identity=Identity{logic:0,content:0};
const NEXT: Identity=Identity{logic:0,content:u64::MAX};
const TARGET: Identity=Identity{logic:u64::MAX,content:u64::MAX};
const FOREIGN: Identity=Identity{logic:u64::MAX,content:0};

struct Candidate<const N:u32>;
impl<const N:u32> Game for Candidate<N> {
    type Args=();
    fn registration()->Registration {
        let reg=Registration::new();
        if N==0 {return reg;}
        let reg=reg.continues(TARGET,OLD,vec![]).continues(TARGET,NEXT,vec![]);
        if N==1 {reg} else {reg.continues(TARGET,OLD,vec![])}
    }
    fn setup(_: &mut World,_:&()) {}
    fn tick(_: &mut World,_:&Input,_:&()) {}
}
fn emit(id:Identity) {
    println!("{}\n{}",id.logic,id.content);
}
fn exercise<const N:u32>() {
    let reg=Candidate::<N>::registration();
    let paths=reg.continued_identities().collect::<Vec<_>>();
    println!("{}",paths.len());
    for id in paths {emit(id);}
    for saved in [OLD,NEXT,TARGET,FOREIGN] {
        let bytes=Sim::new::<G>((),7,saved).unwrap().save();
        let id=Sim::identity_of(&bytes).unwrap();
        emit(id);
        let wire=encode(&id);
        assert_eq!(&bytes[12..28],&wire);
        for b in wire {println!("{b}");}
        let target=reg.continuation_target(saved);
        println!("{}",u8::from(target.is_some()));
        emit(target.unwrap_or_default());
        for current in [OLD,NEXT,TARGET,FOREIGN] {
            println!("{}",u8::from(reg.accepts_identity(saved,current)));
            match Sim::adopt_save::<Candidate<N>>(&bytes,current,None) {
                Ok((sim,kind))=>{
                    println!("{}",match kind.as_str() {"continued"=>1,"restored"=>2,_=>panic!()});
                    emit(Sim::identity_of(&sim.save()).unwrap());
                }
                Err(refusal)=>{
                    assert_eq!(refusal.saved_identity,Some(saved));
                    println!("{}",if refusal.identity_changed {3} else {4});
                    emit(refusal.saved_identity.unwrap());
                }
            }
        }
    }
}
fn main() {
    for saved in [OLD,NEXT,TARGET,FOREIGN] {
        eprintln!("{}\n{}",saved.logic,saved.content);
        let bytes=Sim::new::<G>((),7,saved).unwrap().save();
        for b in &bytes[..28] {eprintln!("{b}");}
    }
    exercise::<0>();
    exercise::<1>();
    exercise::<2>();
}
