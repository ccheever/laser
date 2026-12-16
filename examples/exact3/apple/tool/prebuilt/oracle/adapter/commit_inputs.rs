    let mut stage=0;
    let mut current=Some(current);
    let mut inputs=Some(inputs);
    let mut actual=String::new();
    loop {
        let answer=match stage {
            0=>Ok(()),
            1=>read.unchanged(),
            2=>read.configured(&inputs.as_ref().unwrap().configuration),
            3=>current.take().unwrap()().map(|k|actual=k),
            4=>inputs.take().unwrap().verify(),
            _=>unreachable!(),
        };
        stage=k::at_prebuilt_commit_inputs(stage,answer.is_ok(),key.as_bytes(),actual.as_bytes()).unwrap();
        match stage {
            0|5=>return answer,
            6=>return Err("development host inputs changed during rebuild; retry open ios".into()),
            _=>(),
        }
    }
