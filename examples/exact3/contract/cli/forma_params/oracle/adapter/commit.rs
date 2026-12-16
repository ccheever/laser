    let commit = |cx: &mut crate::cx::CompileCx<'_>, text: &str, disk: Option<&str>| -> Result<(),String> {
        let mut plan_map=None;
        let mut publish=Some(publish);
        let mut error=None;
        let mut restore=None;
        let mut state=0;
        let mut ok=true;
        loop {
            state=cli_k::cli_edit_design_token_in(state,disk.is_none(),ok).unwrap();
            let res=match state {
                1=>check_with(cx,text).map(|answer|plan_map=Some(answer)),
                2=>exact_forma::write_file(&path,disk.unwrap(),text),
                3=>{
                    let (plan,map)=plan_map.take().unwrap();
                    publish.take().unwrap()(plan,map)
                }
                4=>exact_forma::write_file(&path,text,disk.unwrap()),
                5=>{cx.advance_design_text(&path,text.to_string());Ok(())}
                6=>return Ok(()),
                7=>return Err(error.unwrap()),
                8=>{
                    let e:String=error.unwrap();
                    let r:String=restore.unwrap();
                    return Err(buffer(|dst|cli_k::cli_fp_restore(e.as_bytes(),r.as_bytes(),dst).unwrap()).unwrap())
                }
                _=>unreachable!()
            };
            ok=res.is_ok();
            if let Err(e)=res {
                if state==4 {restore=Some(e)} else {error=Some(e)}
            }
        }
    };
