let mut phase=k::at_measure_put(0,true).unwrap();
let mut failure=None;
loop{
    let result:Result<()>=match phase{
        0=>break,
        1=>fs::create_dir_all(directory).map_err(|e|format!("cannot make the staging directory: {e}").into()),
        2|3=>{
            let name=&names[(phase-2) as usize];
            fs::create_dir(directory.join(name)).map_err(|e|match e.kind(){
                std::io::ErrorKind::AlreadyExists=>unfit(&format!("holds {name}")),
                _=>format!("cannot stage {name}: {e}").into(),
            })
        }
        4|5=>{
            let i=(phase-4) as usize;
            copy_into(&pair[i].bundle,&directory.join(&names[i]))
        }
        6=>{let _=fs::remove_dir(directory.join(&names[0]));Ok(())}
        7=>return Err(failure.unwrap()),
        _=>unreachable!()
    };
    phase=k::at_measure_put(phase,result.is_ok()).unwrap();
    if let Err(e)=result{failure=Some(e)}
}
