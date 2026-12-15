#[cfg(test)]
pub(crate) fn history_scroll_probes(plan:&Plan) {
    let flags=[back_or_select(plan) as u8,client(plan) as u8,scalar_session(plan) as u8];
    history_client_input(plan,true).record("scroll_client",&flags);
    let mut a=history_frame_input(plan,0);
    let mut tags=vec![];
    for i in 0..plan.regions.len() {
        let id=RegionsId(i as u32);
        tags.push(match entry_frame(plan,id) {
            Some(None)=>1, Some(Some(_))=>2, None if router_tabs(plan,id)=>3, None=>0,
        });
    }
    a.record("scroll_frames",&tags);
    for (mode,s) in [(1,path_rules(plan)),(2,private_pattern(plan))] {
        a.m[0]=mode;
        a.m[2]=crate::list_window::enabled(plan) as u32;
        let mut bytes=vec![s.is_some() as u8];
        bytes.extend(s.unwrap_or_default().bytes());
        a.record("scroll_frames",&bytes);
    }
}
