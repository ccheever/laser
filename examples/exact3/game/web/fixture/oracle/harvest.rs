use exact_game_core::{Sim,data};
use exact_game_web::{Session,WebGame};
use exact_game_web_fixture::{Args,Drift,Receipt};
use exact_game_drift::{Body,SEED};

fn inspect(i:usize,bodies:u32,bits:u32,pointer:[i32;2]){
    let [a,b]=pointer;
    let mut sim=Sim::new::<Drift>(Args{bodies,..Args::default()},SEED,Drift::identity()).unwrap();
    sim.edit(|w|{
        let entity=w.query::<&Body>().iter().next().map(|(e,_)|e);
        if let Some(e)=entity {w.get_mut::<Body>(e).unwrap().position.x=f32::from_bits(bits);}
        w.resource_mut::<Receipt>().pointer=pointer;
    });
    let x=if bodies==0 {0} else {bits};
    let delivery=format!("{{\"x_bits\":{x},\"pointer\":[{a},{b}]}}");
    println!("pub fn test_inspect_{i}() -> bool:");
    println!("\tvar dst: FixedArray[u8, 128]=fixed_new()");
    for (wire,text) in [(false,Drift::inspect(&sim)),(true,delivery)] {
        let n=text.len();
        let args=format!("delivery: {wire}, present: {}, x: {bits}, a: as_i32({}), b: as_i32({})",bodies>0,a as u32,b as u32);
        println!("\tdst[0]=77");
        println!("\tif gwf_inspect({args}, edit dst: dst.as_mut_slice().take_mut({}))!=0 or dst[0]!=77: return false",n-1);
        println!("\tif gwf_inspect({args}, edit dst: dst.as_mut_slice().take_mut({n}))!={n}: return false");
        println!("\tif not dst.as_slice().eq_at(0,b{text:?}): return false");
    }
    println!("\treturn true");
}

fn main(){
    let id=Drift::identity();
    println!("pub fn test_identity() -> bool:");
    println!("\treturn gwf_identity(false)=={} and gwf_identity(true)=={} and gwf_schema()=={SEED} and gwf_compact()",id.logic,id.content);
    let mut seed=0x243089u32;
    for (i,bits) in [17,0,0x80000000,1,0x7f7fffff,0xff800000,0x7f800000,0x7fc00000,0x3dcccccd,0x40000000]
        .into_iter().chain((0..8).map(|_|{seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);seed})).enumerate(){
        let pointer=if i==0 {[i32::MIN,i32::MAX]} else {[bits as i32,!(bits as i32)]};
        inspect(i,u32::from(i!=0),bits,pointer);
    }
    for (i,(rest,at,n)) in [(false,0,60),(false,0,59),(false,0,60),(true,0,1),(false,3,3),
            (true,0,0),(true,u32::MAX as u64,1),(false,1,1),(false,4,3),(true,u64::MAX,2)].into_iter().enumerate(){
        let mut s=Session::new(1,1);
        let args=Args{rest,panic_at:at,..Args::default()};
        s.bytes=data::encode(&args);
        s.bytes.extend(SEED.to_le_bytes());
        assert_eq!(s.make::<Drift>(),0);
        assert_eq!(s.attach(0,544.,544.,1.),0);
        let result=s.advance(n);
        println!("pub fn test_tick_{i}() -> bool:");
        println!("\tlet args=gwf_setup(bodies: {},rest: {rest},panic_at: {at})",args.bodies);
        println!("\tif args.bodies!={} or args.rest!={rest} or args.panic_at!={at}: return false",args.bodies);
        println!("\t// advance {n}: {result} {:?}",s.message);
        let action=if result==0 {0} else if s.message.contains("fixture panic at tick") {2} else {1};
        for now in 0..n {
            println!("\tif gwf_tick(now: {now},at: {at})!={}: return false",if now+1==n {action} else {0});
        }
        if action==2 {
            let msg=format!("fixture panic at tick {at}");
            assert!(s.message.contains(&msg));
            let len=msg.len();
            println!("\tvar buf: FixedArray[u8, {len}]=fixed_new()");
            println!("\tif gwf_panic(at: {at},edit dst: buf.as_mut_slice().take_mut({}))!=0: return false",len-1);
            println!("\tif gwf_panic(at: {at},edit dst: buf.as_mut_slice())!={len} or not buf.as_slice().eq_at(0,b{msg:?}): return false");
        }
        println!("\treturn true");
    }
    let msg=format!("fixture panic at tick {}",u64::MAX);
    println!("pub fn test_unsigned() -> bool:");
    println!("\tvar dst: FixedArray[u8, 64]=fixed_new()");
    println!("\treturn gwf_panic(at: {},edit dst: dst.as_mut_slice())=={} and dst.as_slice().eq_at(0,b{msg:?})",u64::MAX,msg.len());
    println!("pub fn test_tick_limit() -> bool:");
    println!("\treturn gwf_tick_mode(now: 18446744073709551615,at: 1,checked: true)==3 and gwf_tick_mode(now: 18446744073709551615,at: 1,checked: false)==0");
    println!("pub fn test_precedence() -> bool:");
    println!("\treturn gwf_tick(now: 4294967294,at: 4294967295)==1 and gwf_tick(now: 18446744073709551615,at: 0)==0");
}
