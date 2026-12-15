pub(crate) fn canvas(plan: &exact_plan::Plan, app: &std::path::Path) -> crate::Result<Vec<String>> {
    at_draw_publish(canvas_selection(plan,app,false,None)?)
}

fn canvas_selection(plan:&exact_plan::Plan,app:&std::path::Path,resident:bool,
                    target:Option<&std::path::Path>)->crate::Result<CanvasSelection> {
    let mut worker=None;
    at_draw_run(plan,resident,|| at_draw_fetch(|op,value| {
        let arg=std::str::from_utf8(value).unwrap();
        match op {
            1=>(if app.join(arg).is_file() {1} else {2},Vec::new()),
            2=>match drawing_worker(app,target) {
                Ok(path)=>{worker=Some(path);(1,Vec::new())},
                Err(e)=>(2,e.to_string().into_bytes())
            },
            3=>match tool_command(worker.take().unwrap()).current_dir(app).arg(arg).output() {
                Ok(output) if output.status.success()=>(1,output.stdout),
                Ok(output)=>(3,output.stderr),
                Err(e)=>(2,e.to_string().into_bytes())
            },
            _=>unreachable!()
        }
    }),|_,message|eprintln!("{message}"))
}
