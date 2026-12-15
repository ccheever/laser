let state_tag = |s| match s {
    TicketState::Live => 1,
    TicketState::Consumed => 2,
    TicketState::Cancelled => 3,
    TicketState::Unknown => 4,
};
let caps: Vec<_> = data.take_calls().iter().map(|i| i.capability).collect();
let states: Vec<_> = caps.iter().map(|&c| state_tag(data.state(c))).collect();
let events = data.take_events();
let mut wrong=caps[4];
wrong.record=caps[0].record;
let forged=state_tag(data.state(wrong));
let target=matches!(data.target(caps[9]),Some(Target::Mutation{index:0,..}));
data.spent(caps[9],Some(Failure::unspecified()),Err(None));
let spent=state_tag(data.state(caps[9]));
println!("CDV ledger {forged} {target} {spent} {} {} {:?} {:?} {:?}",data.pending_failures().len(),data.pending_failures()[0].1,states,events.released,events.cancelled);
