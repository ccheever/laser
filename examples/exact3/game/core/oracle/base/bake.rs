include!("bake_def.rs");

struct Empty;
impl Game for Empty {
    type Args=();
    fn registration()->Registration { Registration::new() }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}
fn observe<G:Game<Args=()>,A:Authored>(rows:u32,read:fn(&Sim)->u32){
    let listed=A::bake();
    let expected=authoring::describe::<G,A>().unwrap().digest();
    let found=listed.map_or(0,LookBake::description);
    for v in [listed.is_some() as u64,found,expected,rows as u64] { eprintln!("{v}"); }
    let result=G::look_bake();
    let sim=Sim::new::<G>((),1,Identity::default());
    let mut out=[0u64;5];
    match (result,sim) {
        (Ok(bake),Ok(mut sim))=>{
            out[1]=bake.is_some() as u64;
            out[2]=bake.map_or(0,LookBake::description);
            sim.present(&Settings::default());
            out[3]=read(&sim) as u64;
            let mut view=View::new(ViewId(0),Size { width:80.0,height:60.0 },1.0);
            sim.view(&mut view,&Settings::default());
            out[4]=read(&sim) as u64;
        }
        (Err(reason),Err(SimError::InitialContent(actual)))=>{
            assert_eq!(reason.data,actual.data);
            out[0]=reason.data.code.strip_prefix('E').unwrap().parse().unwrap();
        }
        _=>panic!("look_bake and session creation disagree")
    }
    for value in out {println!("{value}");}
}
fn main(){
    observe::<first::Picture,first::Listed>(1,|sim|sim.looks().instances::<first::Drawn>().next().unwrap().1.0);
    observe::<second::Picture,second::Listed>(1,|sim|sim.looks().instances::<second::Drawn>().next().unwrap().1.0);
    observe::<AssetGame,Finalized>(0,|_|0);
    observe::<MissingAsset,Finalized>(0,|_|0);
    observe::<Empty,()>(0,|_|0);
    for v in [data::fnv1a(b"Style"),data::fnv1a(b"clear"),17,29] {eprintln!("{v}");}
}
