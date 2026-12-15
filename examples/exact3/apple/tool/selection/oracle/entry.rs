// Observe the two call sites independently from the worker and selection
// results. Keep the original wrappers around these two event recorders.
fn canvas(_: &Plan,_:&std::path::Path)->Result<Vec<String>> {
    Ok(vec!["canvas".into()])
}
fn canvas_selection(_: &Plan,app:&std::path::Path,resident:bool,target:Option<&std::path::Path>)->Result<CanvasSelection> {
    Ok(CanvasSelection{drawers:vec![],has_undrawn:resident,
        single_refusal:target.map(|t|if t==app {"same".into()} else {"changed".into()}),refusals:vec![]})
}
