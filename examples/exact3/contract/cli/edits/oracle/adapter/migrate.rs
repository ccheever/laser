use std::process::ExitCode;
use std::io::Write;

pub(super) fn run(args: &[String]) -> ExitCode {
    let file=args.first().map_or("",String::as_str);
    let mut state=[0;7];
    let mut before=String::new();
    let mut after=String::new();
    let mut detail=String::new();
    let mut errors=Vec::new();
    let mut dst=vec![0;128];
    let mut ok=true;
    loop {
        let n=cli_k::migrate::cli_migrate_run(args.len().try_into().unwrap(),file.as_bytes(),1,1,state[2],ok,
            before.as_bytes(),after.as_bytes(),detail.as_bytes(),errors.len().try_into().unwrap(),&mut state,&mut dst).unwrap();
        if n == -1 {
            let size=(dst.len()*2).min(u32::MAX as usize);
            assert!(size>dst.len());
            dst.resize(size,0);
            continue;
        }
        let bytes=&dst[..usize::try_from(n).unwrap()];
        match state[5] {
            1 => std::io::stdout().write_all(bytes).unwrap(),
            2 => std::io::stderr().write_all(bytes).unwrap(),
            0 => (),
            _ => unreachable!(),
        }
        detail.clear();
        ok=true;
        match state[3] {
            0 => return ExitCode::from(u8::try_from(state[4]).unwrap()),
            23 => match std::fs::read_to_string(file) {
                Ok(src) => before=src,
                Err(e) => {detail=e.to_string(); ok=false;}
            },
            24 => match contract::CompileSession::new().migrate_path_source(file.as_ref(),&before) {
                Ok(text) => after=text,
                Err(list) => {errors=list; ok=false;}
            },
            25 => if let Err(e)=std::fs::write(file,&after) {
                detail=e.to_string();
                ok=false;
            },
            26 => detail=errors[state[6] as usize].to_string(),
            _ => unreachable!(),
        }
    }
}
