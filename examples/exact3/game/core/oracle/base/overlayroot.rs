include!("seen.rs");
struct Overlay;
impl Game for Overlay {
    type Args=();
    fn registration()->Registration { Registration::new().list(list()) }
    fn setup(_: &mut World,_:&()) {}
    fn tick(_: &mut World,_:&Input,_:&()) {}
    fn view(_: &Read, v:&mut ViewTick) {
        let n=v.size_points().width as u32;
        for i in [3u32,1,2,0] {
            if n==i+1 || n==6 { continue; }
            let value=Seen(20+i*10+if i==2 {0} else {n});
            if i>=2 { v.instance(&i).look(value); }
            else { v.look(Entity{index:i,generation:7},value); }
        }
    }
}

fn owner(i:u32)->Owner {
    if i<2 { Owner::Entity(Entity{index:i,generation:7}) }
    else { Owner::Instance{scope:(0,u32::MAX),key:i.to_le_bytes().as_slice().into()} }
}

fn main() {
    let sim=Sim::new::<Overlay>((),1,Identity::default()).unwrap();
    let mut view=View::new(ViewId(2),Size{width:7.,height:5.},1.);
    for n in [7u32,1,2,3,4,5,6,7] {
        view.resize(Size{width:n as f32,height:5.},1.);
        sim.view(&mut view,&Settings::default());
        let looks=view.looks();
        eprintln!("{n}");
        println!("{}",looks.len());
        println!("{}",looks.serial());
        for i in 0..5u32 {
            let item=looks.row::<Seen>(&owner(i));
            println!("{}",item.map_or(0,|(a,_)|a.0));
            println!("{}",item.and_then(|(_,b)|b).map_or(0,|x|x.0));
        }
        let since=looks.serial().saturating_sub(3);
        let mut order=0u64;
        for row in looks.changes(since) {
            let i=(0..4).find(|&i|&owner(i)==row.owner()).unwrap();
            let kind=match row.change() { Change::Added=>1,Change::Changed=>2,Change::Removed=>3 };
            order=order.wrapping_mul(257).wrapping_add(u64::from(i)*4+kind);
        }
        println!("{}",u64::from(looks.starts_over(since)));
        println!("{order}");
    }
}
