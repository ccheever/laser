use crate::rng;
pub fn run(seed:u64, s:&crate::gen::Size, calls:bool) -> (String,Vec<Event>,bool) {
    let size=Size{states:s.states,derives:s.derives,actions:s.actions,depth:s.depth,
                  events:s.events,schedule:s.schedule,stale_reads:s.stale_reads};
    let mut g=Gen::new(seed,&size);
    g.calls=calls;
    (g.program(), g.events(), g.called)
}

pub fn route_table() -> String {
    nav::table()
}
