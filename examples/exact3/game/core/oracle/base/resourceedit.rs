#![allow(dead_code, unused_imports)]
include!("resource_blob.rs");

mod tables {
    include!("table.rs");
    pub fn register(r:Registration)->Registration {r.list(list())}
    pub fn setup(w:&mut World){w.insert_resource(Table {rows:vec![0.5,-0.0,1.5]});}
    pub fn emit(s:&Sim,t:&Sim) {
        let v=s.world().resource::<Table>();
        let other=t.world().resource::<Table>();
        super::report(&encode(&*v),&encode(&*other),std::ptr::eq(&*v,&*other),v.rows[1].to_bits() as u64);
    }
    pub fn send(w:&Read) {
        super::input(Table::ID,&encode(&*w.resource::<Table>()));
    }
    pub fn change(w:&World,a:u32,b:u32) {
        let mut item=w.resource_mut::<Table>();
        item.rows[1]=f32::from_bits(a);
        item.rows[2]=f32::from_bits(b);
    }
}
struct Example;
impl Game for Example {
    type Args=();
    fn registration()->Registration {tables::register(Registration::new().list(list()))}
    fn setup(w:&mut World,_:&()) {
        tables::setup(w);
        w.insert_resource(Blob(vec![0,255,1,128,64]));
        w.insert_resource(Seen(3));
    }
    fn tick(_:&mut World,_:&Input,_:&()) {}
}

fn input(id:u64,bytes:&[u8]) {
    eprintln!("{id}\n{}",bytes.len());
    for v in bytes {eprintln!("{v}");}
}
fn fold(bytes:&[u8])->u64 {
    bytes.iter().fold(0u64,|v,b|v.wrapping_mul(257).wrapping_add(u64::from(*b)))
}
fn report(now:&[u8],before:&[u8],same:bool,raw:u64) {
    for value in [now.len() as u64,fold(now),fold(before),same as u64,raw] {println!("{value}");}
}
fn show(s:&Sim,t:&Sim) {
    tables::emit(s,t);
    let x=s.world().resource::<Blob>();
    let y=t.world().resource::<Blob>();
    report(&encode(&*x),&encode(&*y),std::ptr::eq(&*x,&*y),x.0[1] as u64);
    let x=s.world().resource::<Seen>();
    let y=t.world().resource::<Seen>();
    report(&encode(&*x),&encode(&*y),std::ptr::eq(&*x,&*y),x.0 as u64);
}
fn main(){
    let mut sim=Sim::new::<Example>((),23,Identity::default()).unwrap();
    tables::send(&sim.world());
    input(Blob::ID,&encode(&*sim.world().resource::<Blob>()));
    input(Seen::ID,&encode(&*sim.world().resource::<Seen>()));
    let cp=sim.checkpoint();
    let before=cp.open();
    show(&sim,&before);
    for pass in 0..12u32 {
        let a=[0x80000000,0x7f801234,0xff800000,0x00000000][(pass%4) as usize];
        let b=0x3fc00000+pass;
        let x=255-pass*9;
        let y=64+pass;
        let z=3+pass;
        for value in [a,b,x,y,z] {eprintln!("{value}");}
        sim.edit(|w| {
            let item=w.resource_mut::<Blob>();
            assert_eq!(item.0.len(),5);
        });
        show(&sim,&before);
        sim.edit(|w|tables::change(w,a,b));
        show(&sim,&before);
        sim.edit(|w| {
            let mut item=w.resource_mut::<Blob>();
            item.0[1]=x as u8;
            item.0[4]=y as u8;
            w.resource_mut::<Seen>().0=z as u8;
        });
        show(&sim,&before);
        if pass%3==2 {sim.restore(&cp).unwrap();}
        show(&sim,&before);
    }
}
