use exact_game_core::{AdoptOutcome, Game, Identity, Registration, Sim};
use exact_game_drift::{Args, Drift};

fn id(x: u64) -> Identity {
    Identity {logic:x, content:1}
}
fn check(reg: &Registration, path: &[u64], current: u64, chain: bool) {
    for old in [0, 101,102,103,104] {
        let accepts = reg.accepts_identity(id(old), id(current));
        let target = reg.continuation_target(id(old));
        let listed = reg.continued_identities().map(|x|x.logic.to_string()).collect::<Vec<_>>();
        let numbers = path.iter().map(|x|x.to_string()).collect::<Vec<_>>();
        println!("{} {} {} {} {} {} {}",u8::from(chain),current,old,u8::from(accepts),target.map_or(0, |t|t.logic),numbers.join(","),listed.join(","));
    }
}
fn main() {
    for edges in [
        vec![(101,102),(102,103)],vec![(102,103),(101,102)],vec![(101,102),(102,101)],
        vec![(101,102),(101,103)],vec![(101,101)],vec![(103,102)],vec![(101,102)],
        vec![(101,103),(102,104)],vec![(101,102),(102,104),(104,103)],
    ] {
        let path:Vec<_>=edges.iter().flat_map(|&(a,b)| [a,b]).collect();
        let reg=Registration::new().continues_chain(id(103),edges.into_iter().map(|(a,b)|(id(a),id(b),vec![])).collect());
        for current in [103,104] { check(&reg,&path,current,true); }
    }
    for edges in [vec![(101,103)],vec![(103,103)],vec![(101,103),(101,103)],vec![(101,103),(102,104)],vec![(101,103),(102,103)]] {
        let path:Vec<_>=edges.iter().flat_map(|&(a,b)| [a,b]).collect();
        let mut reg=Registration::new();
        for (from,to) in edges { reg=reg.continues(id(to),id(from),vec![]); }
        check(&reg,&path,103,false);
    }
    for outcome in [AdoptOutcome::Continued,AdoptOutcome::Restored(Default::default()),AdoptOutcome::Restarted("why".into())] {
        assert_eq!(outcome.refusal(),if matches!(outcome,AdoptOutcome::Restarted(_)){Some("why")}else{None});
        assert_eq!(outcome.report().is_some(),matches!(outcome,AdoptOutcome::Restored(_)));
        println!("label {}",outcome.as_str());
    }
    let bytes=Sim::new::<Drift>(Args::default(),23,id(101)).unwrap().save();
    assert!(Drift::registration().accepts_identity(id(101),id(101)));
    let (_,outcome)=Sim::adopt_save::<Drift>(&bytes,id(101),None).unwrap();
    println!("same {}",outcome.as_str());
    for candidate in [id(102),Identity{logic:101,content:u64::MAX}] {
        let e=Sim::adopt_save::<Drift>(&bytes,candidate,None).err().unwrap();
        assert_eq!(e.to_string(),e.reason);
        println!("refuse {} {} {} {} {}",candidate.logic,candidate.content,u8::from(e.saved_identity.is_some()),u8::from(e.identity_changed),e.reason);
    }
    let e=Sim::adopt_save::<Drift>(&[],id(101),None).err().unwrap();
    println!("invalid {} {}",u8::from(e.saved_identity.is_some()),u8::from(e.identity_changed));
}
