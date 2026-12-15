// Translate the Rust refusal to all indistinguishable payload indexes.
// Multiple instances may have the same authored name before '#'.
let matches=|key:&str,name:StrId|plan.str(name).split('#').next()==Some(key);
let slot_ids=|key:&str|plan.slots.iter().enumerate()
    .filter_map(|(i,s)|matches(key,s.name).then_some(i)).collect::<Vec<_>>();
let (kind,ids):(u64,Vec<usize>)=match &result {
    None=>(0,vec![0]),
    Some(Reason::Resource{resource})=>(1,plan.resources.iter().enumerate()
        .filter_map(|(i,r)|matches(resource,r.name).then_some(i+1)).collect()),
    Some(Reason::Mutation{mutation})=>(2,plan.mutations.iter().enumerate()
        .filter_map(|(i,r)|matches(mutation,r.name).then_some(i+1)).collect()),
    Some(Reason::StateBinding{slot,..})=>(6,slot_ids(slot)),
    Some(Reason::UrlInputBinding{input,..})=>(7,inputs.iter().enumerate()
        .filter_map(|(i,s)|(s==input).then_some(i+1)).collect()),
    Some(Reason::Slot{slot,why})=>(if *why==SlotReason::Owner{16}else{17},slot_ids(slot)),
    Some(Reason::Unproved{why:"dynamic region or guard state"})=>(18,vec![0]),
    Some(Reason::Unproved{why:"dynamic region or guard url input"})=>(19,vec![0]),
    other=>panic!("unrecognized expression reason {other:?}"),
};
assert!(!ids.is_empty());
let expected=ids.iter().map(|i|(((*i as u64)<<32)|kind).to_string()).collect::<Vec<_>>().join(",");
let words=|v:&[u32]|v.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
record(format!("proof {} {} {} {} {}",words(&headers),words(&reads),words(&slots),located,expected));
