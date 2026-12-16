/// Collect bindings, calls and sources in one pass.
pub fn summary(file:&File)->FileRefSummary{
    let [bound,members_bound,called,sources,_]=crate::sc_bridge::collect(file,true,|_|{});
    FileRefSummary{bound,members_bound,called,sources}
}
