use exact_game_core::{Game, Identity, Registration, Sim, World, Input, LoadError, SimError};

fn id(logic: u64) -> Identity { Identity{logic,content:7} }
struct GameHook<const N: u8>;
impl<const N: u8> Game for GameHook<N> {
    type Args=();
    fn registration() -> Registration {
        let reg=Registration::new();
        match N {
            0 => reg,
            1 => reg.continues(id(3), id(1), vec![]).continues(id(3), id(2), vec![]),
            2 => reg.continues_chain(id(3), vec![(id(2),id(3),vec![]),(id(1),id(2),vec![])]),
            3 => reg.continues(id(3), id(3), vec![]),
            4 => reg.continues_chain(id(3), vec![(id(1),id(2),vec![]),(id(2),id(1),vec![])]),
            5 => reg.continues(id(3),id(3),vec![]).continues_chain(id(3),vec![(id(2),id(2),vec![])]),
            _ => unreachable!(),
        }
    }
    fn setup(_: &mut World, _: &()) {}
    fn tick(_: &mut World, _: &Input, _: &()) {}
}

fn check<const N:u8>(saved: Identity) {
    let source=Sim::new::<GameHook<0>>((), 11, saved).unwrap().save();
    let reg=GameHook::<N>::registration();
    let current=id(3);
    let list=reg.continued_identities().collect::<Vec<_>>();
    let target=reg.continuation_target(saved);
    eprintln!("{N}");
    eprintln!("{}",list.len());
    for name in list {
        eprintln!("{}",name.logic);
        eprintln!("{}",name.content);
    }
    for b in &source[..28] { eprintln!("{b}"); }
    let mut row=vec![u64::from(reg.accepts_identity(saved,current)),
                     u64::from(reg.accepts_identity(saved,saved)),
                     u64::from(reg.accepts_identity(saved,id(4))),
                     target.map_or(0,|t|t.logic),target.map_or(0,|t|t.content)];
    for reported in [false,true] {
        let result=if reported {
            Sim::load_reported::<GameHook<N>>(&source).map(|pair|pair.0)
        } else {
            Sim::load::<GameHook<N>>(&source)
        };
        match result {
            Ok(sim) => {
                let identity=Sim::identity_of(&sim.save()).unwrap();
                let callback=sim.identity_acceptance();
                row.extend([0,identity.logic,identity.content,u64::from(callback.is_some()),
                            u64::from(callback.is_some_and(|accepts|accepts(&sim,saved,current)))]);
            }
            Err(LoadError::Registration(SimError::InitialContent(fragment))) => {
                let code=match fragment.data.code {"E0138"=>138,"E0139"=>139,s=>panic!("{s}")};
                row.extend([code,0,0,0,0]);
            }
            Err(e) => panic!("{e:?}"),
        }
    }
    for word in row { println!("{word}"); }
}
fn main() {
    for old in [id(1),id(2),id(3),id(4),Identity{logic:1,content:8}] {
        check::<0>(old);
        check::<1>(old);
        check::<2>(old);
        check::<3>(old);
        check::<4>(old);
        check::<5>(old);
    }
}
