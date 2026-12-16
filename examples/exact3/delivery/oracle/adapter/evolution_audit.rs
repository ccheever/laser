// Feed the same manifests to the complete stock beta and GA predicates
// and to the actual adapter, including its projection of each refusal.
use super::{Seed,stock};
use stock::{CollectionEvolutionEntry,EvolutionManifest,VersionRange};

mod typed {
    use super::*;
    use stock::{EvolutionRefusal,OtaEvolutionVerdict};
    use crate::admission::{text,get};
    include!(env!("EVOLUTION_ADAPTER"));
}

fn range(rng:&mut Seed)->VersionRange{
    let low=match rng.next()%32{0=>0,1=>u32::MAX,_=>1};
    let high=match rng.next()%32{0=>0,1=>u32::MAX,_=>1+(rng.next()%4) as u32};
    VersionRange::new(low,high)
}

fn manifest(rng:&mut Seed)->EvolutionManifest{
    let mut m=EvolutionManifest{collections:Default::default(),byte_store:range(rng),
        game_save:(rng.next()%2==0).then(||range(rng))};
    for key in ["","a","aa","一","😀"] {
        if rng.next()%3!=0{continue;}
        m.collections.insert(key.into(),CollectionEvolutionEntry{sourced:rng.next()%2==1,
            shape_digest:rng.next() as u64,shape:range(rng),
            outbox_ops:(rng.next()%2==0).then(||range(rng))});
    }
    m
}

pub(super) fn exercise(trials:usize)->[usize;2] {
    let mut rng=Seed(0xc0ad44708b98233a);
    for i in 0..trials {
        let a=manifest(&mut rng);
        let mut b=if i%3==0{manifest(&mut rng)}else{a.clone()};
        if let Some((_,row))=b.collections.iter_mut().next() {
            match i%7{
                0=>row.sourced=!row.sourced,
                1=>row.shape_digest^=1<<63,
                2=>row.shape=range(&mut rng),
                3=>row.outbox_ops=Some(range(&mut rng)),
                4=>row.outbox_ops=None,
                _=>{}
            }
        }
        let bridge=(rng.next()%2==0).then(||manifest(&mut rng));
        assert_eq!(typed::check_beta_ota_evolution(&a,&b),stock::check_beta_ota_evolution(&a,&b),"{i} {a:?} {b:?}");
        assert_eq!(typed::check_ga_ota_evolution(bridge.as_ref(),&a,&b),
            stock::check_ga_ota_evolution(bridge.as_ref(),&a,&b),"{i} {a:?} {b:?} {bridge:?}");
    }
    [trials,trials]
}
