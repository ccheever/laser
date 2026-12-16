
#[test]
fn cd_generated_directory() {
    use exact_core::door::{CapabilityClass, OwnerKind, ScopeId};
    use std::{hint::black_box,mem::size_of,time::Instant};
    let cap=|ticket:u64|Capability{ticket, record:CapabilityRecord {
        session_id:ticket.rotate_left(13),ticket_slot:ticket as u32,ticket_gen:!ticket as u32,
        owner_kind:if ticket&1==1 {OwnerKind::Durable} else {OwnerKind::Ui},
        scope_id:if ticket&2==0 {ScopeId::UiGeneration(!ticket)}
            else {ScopeId::Durable{session_lineage:ticket,op_id:!ticket}},
        class:match ticket%3 {0=>CapabilityClass::Timer,1=>CapabilityClass::Resource,_=>CapabilityClass::Subscription},
        expected_seq:(ticket&4==0).then_some(!ticket),
    }};
    let mut linked=Directory::default();
    let mut reference=cd_empty_data();
    linked.try_reserve(256).unwrap();
    let mut seed=0x583176ea5541c09bu64;
    let mut hits=0;
    for i in 0..1_000_000 {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let ticket=(seed>>56).wrapping_mul(0x0101010101010101);
        let mut c=cap(ticket);
        match (seed>>12)%5 {
            0|1=>{
                let t=match seed%3 {
                    0=>Target::Resource(seed as usize),
                    1=>Target::Member{family:!seed as usize,id:seed as usize},
                    _=>Target::Mutation{index:seed as usize,source:exact_plan::StrId(seed as u32),
                        fetch:(seed&8==0).then_some(!seed as usize)},
                };
                linked.insert(ticket,(c,t));
                reference.live.insert(ticket,(c,t));
            }
            2=>assert_eq!(linked.remove(&ticket),reference.live.remove(&ticket).map(|x|x.1)),
            3=>c.record.ticket_gen^=1,
            _=>{}
        }
        let got=linked.target(c);
        assert_eq!(got,reference.target(c),"operation {i}");
        hits+=usize::from(got.is_some());
        if i%4096==0 {
            let mut keys:Vec<_>=reference.live.keys().copied().collect();
            keys.sort_unstable();
            assert_eq!(linked.ids(),keys);
        }
    }
    println!("GENERATED directory 1000000 {hits}");
    for width in [64,4096] {
        let mut reference=cd_empty_data();
        let mut linked=Directory::default();
        linked.try_reserve(width).unwrap();
        let mut ordered=Vec::with_capacity(width);
        for i in 0..width {
            let c=cap(i as u64);
            let item=(c,Target::Resource(i));
            reference.live.insert(c.ticket,item);
            linked.insert(c.ticket,item);
            ordered.push(item);
        }
        let shipping=|c|reference.target(c);
        let paired=|c:Capability| ordered.binary_search_by_key(&c.ticket,|row|row.0.ticket).ok()
            .filter(|&i|ordered[i].0==c).map(|i|ordered[i].1);
        let laser=|c|linked.target(c);
        let arms:[&dyn Fn(Capability)->Option<Target>;3]=[&shipping,&paired,&laser];
        for round in 0..=15 {
            let mut ns=[0;3];
            let mut sums=[0u64;3];
            for offset in 0..3 {
                let arm=(round+offset)%3;
                let lookup=arms[arm];
                let start=Instant::now();
                for j in 0..100_000u64 {
                    let mut input=cap((j*2654435761)%width as u64);
                    if j%5==0 { input.record.session_id^=1; }
                    if let Some(Target::Resource(index))=black_box(lookup(black_box(input))) {
                        sums[arm]=sums[arm].rotate_left(5)^index as u64;
                    }
                }
                ns[arm]=start.elapsed().as_nanos();
            }
            assert_eq!(sums,[sums[0];3]);
            if round>0 {
                println!("CD_DIRECTORY_PAIRS {width} {round} {} {} {} {} {} {} {}",
                         ns[0],ns[1],ns[2],size_of::<Directory>(),size_of::<(Capability,Target)>(),
                         size_of::<(u64,Capability,Target)>(),reference.live.capacity());
            }
        }
    }
}
