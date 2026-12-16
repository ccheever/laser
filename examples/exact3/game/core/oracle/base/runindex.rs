use exact_game_core::{data, Entity, Owner};

mod scope {
    use super::*;
    type RowKey = (Owner, u64);
    type Erased = ();
    #[derive(Default)]
    pub(super) struct Resolved { pub born: u64 }
    #[derive(Default)]
    pub(super) struct Run {
        pub rows: Vec<(RowKey, Erased, Resolved)>,
        pub same: bool,
        pub used: usize,
        pub declared: usize,
        pub index: Declarations,
    }
    include!("declare.rs");
}

fn main() {
    let mut run = scope::Run::default();
    for (turn, n) in [3u32,83,84,83,3,121,121,121,121].into_iter().enumerate() {
        run.declared=run.used;
        run.used=0;
        run.same=turn!=0 && turn!=8;
        run.index=scope::Declarations::default();
        let stride=if turn>=5 { 31 } else { 1 };
        let offset=if turn>=5 { 5 } else { turn as u32 };
        let mut keys:Vec<u32>=(0..n).map(|i|(i*stride+offset)%n).collect();
        if turn<6 { keys.extend((0..n).rev()); }
        if turn==7 { keys.swap(40,120); }
        eprintln!("{}",u32::from(run.same));
        eprintln!("{}",keys.len());
        let mut slots=0u64;
        let mut births=0u64;
        for (i,key) in keys.into_iter().enumerate() {
            let tag=if turn<5 || key%4!=3 { 2u64 } else { 1 };
            let namespace=if turn<5 { 0 } else { key%3 };
            let index=if turn<5 { 0 } else { key%7 };
            let look=if turn<5 { 6 } else { u64::MAX-u64::from(key%5) };
            for v in [tag,(u64::from(namespace)<<32)|u64::from(index),u64::from(key),look] { eprintln!("{v}"); }
            let owner=if tag==1 {
                Owner::Entity(Entity{index:namespace,generation:index})
            } else {
                Owner::Instance{scope:(namespace,index),key:key.to_le_bytes().as_slice().into()}
            };
            let at=run.declare((owner,look),||());
            slots=slots.wrapping_mul(257).wrapping_add(at as u64);
            let born=&mut run.rows[at].2.born;
            births=births.wrapping_mul(257).wrapping_add(*born);
            *born=(turn as u64+1)*1000+i as u64;
        }
        for word in [run.used as u64,run.rows.len() as u64,u64::from(run.index.0.is_some()),u64::from(run.same),slots,births] {
            println!("{word}");
        }
    }
}
