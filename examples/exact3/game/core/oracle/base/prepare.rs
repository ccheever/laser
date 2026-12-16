use exact_game_core::*;
include!("prepare_def.rs");

const OLD: Identity=Identity{logic:9,content:7};
const NEW: Identity=Identity{logic:12,content:11};
struct Source<T>(std::marker::PhantomData<T>);
impl<T:Data + Default + Clone + 'static> Game for Source<T> {
    type Args=T;
    fn registration()->Registration {Registration::new()}
    fn setup(_: &mut World,_:&T){}
    fn tick(_: &mut World,_:&Input,_:&T){}
}
struct Target<T>(std::marker::PhantomData<T>);
macro_rules! game {
    ($t:ty,$step:expr)=>{
        impl Game for Target<$t> {
            type Args=$t;
            fn registration()->Registration {Registration::new().continues(NEW,OLD,vec![$step])}
            fn setup(_: &mut World,_:&$t){}
            fn tick(_: &mut World,_:&Input,_:&$t){}
        }
    };
}
game!(u64,data::migrate::<u32,u64>(|n|Some(n.into())));
game!(u32,data::migrate::<u64,u32>(|n|n.try_into().ok()));
game!(Fields,named());

fn pending(sim:&Sim)->Vec<u8> {
    let events=sim.holding();
    assert_eq!(events.len(),1);
    let InputKind::Arguments(ref b)=events[0].kind else {panic!()};
    b.clone()
}
fn word(bytes:&[u8])->u64 {
    let mut b=[0;8]; b[..bytes.len()].copy_from_slice(bytes);
    u64::from_le_bytes(b)
}
fn run<A:Data+Default+Clone+'static,G:Game>(op:u64, value:A, next:A){
    let mut old=Sim::new::<Source<A>>(value,27,OLD).unwrap();
    old.set_args(next);
    let save=old.save();
    let before=Sim::inspect(&save).unwrap();
    eprintln!("{op}");
    for b in &save[..28] {eprintln!("{b}");}
    for b in [before.arguments,pending(&old)] {eprintln!("{}\n{}",b.len(),word(&b));}
    for report in [false,true] {
        let result=if report {Sim::load_reported::<G>(&save)}
                   else {Sim::load::<G>(&save).map(|s|(s,data::LoadReport::default()))};
        let row=match result {
            Ok((sim,work))=>{
                let p=Sim::inspect(&sim.save()).unwrap();
                let queued=pending(&sim);
                let found=work.records.iter().find(|r| r.id==data::record_id(&A::shape()));
                [1,p.identity.logic,p.identity.content,p.arguments.len() as u64,word(&p.arguments),
                 queued.len() as u64,word(&queued),found.map_or(0,|r|r.migrated),found.map_or(0,|r|r.changed)]
            }
            Err(LoadError::Decode(data::DecodeError::Reshaped{..}))=>[0;9],
            Err(e)=>panic!("unexpected load result {e:?}"),
        };
        for w in row {println!("{w}");}
    }
}
fn main(){
    eprintln!("{}",data::record_id(&Fields::shape()));
    run::<_,Target<u64>>(3,0_u32,u32::MAX);
    run::<_,Target<u64>>(3,123_u32,1337_u32);
    run::<_,Target<u32>>(4,u32::MAX as u64,11_u64);
    run::<_,Target<u32>>(4,1_u64<<32,0_u64);
    run::<_,Target<u32>>(4,22_u64,u64::MAX);
    run::<_,Target<Fields>>(5,Fields::default(),Fields{paused:false,allow:true});
    run::<_,Target<Fields>>(5,Fields{paused:true,allow:false},Fields::default());
}
