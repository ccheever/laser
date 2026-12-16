use exact_game_core::*;

macro_rules! terms {
    ($($name:ident),+) => {
        $(#[derive(Clone,Copy,Data)] struct $name(u64);)+
    };
}
terms!(Power,Count,Gain,Offset,Price,Size,Rank,Weight);
components! { saved: [Power, Count, Gain, Offset, Price, Size, Rank, Weight] }
struct Example;
impl Game for Example {
    type Args=();
    fn registration()->Registration { Registration::new().list(list()) }
    fn setup(_: &mut World,_:&()) {}
    fn tick(_: &mut World,_:&Input,_:&()) {}
}

fn main() {
    Sim::new::<Example>((),1,Identity::default()).unwrap().edit(|w| {
        let mut ids=Vec::new();
        for i in 0..64u64 {
            let n=i%9;
            let x=i*113+7;
            eprintln!("{n}");
            eprintln!("{x}");
            let id=match n {
                0=>w.spawn(()),
                1=>w.spawn(Power(x)),
                2=>w.spawn((Power(x),Count(x+1))),
                3=>w.spawn((Power(x),Count(x+1),Gain(x+2))),
                4=>w.spawn((Power(x),Count(x+1),Gain(x+2),Offset(x+3))),
                5=>w.spawn((Power(x),Count(x+1),Gain(x+2),Offset(x+3),Price(x+4))),
                6=>w.spawn((Power(x),Count(x+1),Gain(x+2),Offset(x+3),Price(x+4),Size(x+5))),
                7=>w.spawn((Power(x),Count(x+1),Gain(x+2),Offset(x+3),Price(x+4),Size(x+5),Rank(x+6))),
                _=>w.spawn((Power(x),Count(x+1),Gain(x+2),Offset(x+3),Price(x+4),Size(x+5),Rank(x+6),Weight(x+7))),
            };
            ids.push(id);
            println!("{}",id.index);
        }
        let mut a=0;
        for (e,(p,mut c,g)) in w.query::<(&Power,&mut Count,Option<&Gain>)>().iter() {
            a|=1u64<<e.index;
            c.0+=p.0+g.map_or(0,|t|t.0);
        }
        println!("{a}");
        let mut b=0;
        for (e,(o,p,s,r,k,c)) in w.query::<(&Offset,&Price,&Size,Option<&Rank>,Option<&Weight>,&Count)>().iter() {
            b|=1u64<<e.index;
            println!("{}",o.0+p.0+s.0+r.map_or(0,|v|v.0)+k.map_or(0,|v|v.0)+c.0);
        }
        println!("{b}");
        for e in ids {
            println!("{}",w.get::<Count>(e).map_or(0,|x|x.0));
            println!("{}",w.get::<Weight>(e).map_or(0,|x|x.0));
        }
    });
}
