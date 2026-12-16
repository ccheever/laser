// Only decoded string fields enter the path table. The handle job
// decides which record and file win and the first error to return.
pub(super) fn host_artifacts(outputs:&[String])->Result<HostInputs>{
    let count=outputs.len().try_into().unwrap();
    let mut job=[ci::AtHostInputs::default()];
    let mut paths=Vec::new();
    let mut status=ci::at_catalogue_host_begin(count,&mut job).unwrap();
    if status==5 {
        for (i,stream) in outputs.iter().enumerate(){
            for row in cargo_messages(stream){
                let executable=row["executable"].as_str();
                let files=row["filenames"].as_array().into_iter().flatten().filter_map(|s|s.as_str());
                let base=paths.len().try_into().unwrap();
                let (mut data,mut ends)=(Vec::new(),Vec::new());
                for path in executable.into_iter().chain(files){
                    data.extend_from_slice(path.as_bytes());
                    ends.push(data.len().try_into().unwrap());
                    paths.push(PathBuf::from(path));
                }
                let reason=row["reason"].as_str().unwrap_or_default();
                let name=row["target"]["name"].as_str().unwrap_or_default();
                if !ci::at_catalogue_host_row((i+1) as u32,reason.as_bytes(),name.as_bytes(),&data,&ends,base,
                    executable.is_some(),&mut job).unwrap(){
                    return Err("invalid host observation".into());
                }
            }
        }
        status=ci::at_catalogue_host_finish(count,&mut job).unwrap();
    }
    if status!=5 {
        if status==0 {return Err("invalid host publication".into())}
        return Err(ci::write(|dst|ci::at_catalogue_host_error(status,dst)).into())
    }
    let row=job[0];
    Ok(HostInputs{check:paths[row.check as usize].clone(),session:paths[row.session as usize].clone(),
        development:paths[row.development as usize].clone()})
}

pub(super) fn archive_command(args:&mut Vec<String>,wrapper:&DeviceWrapper,key:&str)->Result<Command>{
    let (data,mut cuts)=ci::encode(args);
    cuts.insert(0,0);
    let mut words=vec![0;4+2*args.len()];
    let mut job=[ci::AtArchiveCommand::default()];
    match ci::at_catalogue_launch(&data,&cuts,cfg!(target_os="macos"),&mut words,&mut job).unwrap(){
        1=>return Err("archive recipe lacks its directory".into()),
        2=>(),
        _=>return Err("invalid archive command".into()),
    }
    let row=job[0];
    let position=row.position as usize;
    let key=[key][row.key as usize];
    let directory=&args[row.directory as usize];
    let build=ci::write(|dst|ci::at_catalogue_directory_config(directory.as_bytes(),key.as_bytes(),dst));
    let config=ci::write(|dst|ci::at_catalogue_assignment(false,build.as_bytes(),dst));
    args.splice(position..position,strings(&["--config",&config]));
    let mut command=match row.launcher {
        1=>tool_command("cargo"),
        2=>{
            let mut tool=tool_command("xcrun");
            tool.args(["/usr/bin/env","cargo"]);
            tool
        },
        _=>return Err("invalid archive launcher".into()),
    };
    let path=[&wrapper.path][row.wrapper.path as usize];
    let config=ci::write(|dst|ci::at_catalogue_assignment(true,path.as_os_str().as_encoded_bytes(),dst));
    if config.is_empty(){return Err("device wrapper path is not UTF-8".into())}
    args.splice(position+2..position+2,strings(&["--config",&config]));
    command.env("RUSTC_WRAPPER",path).env("RUSTC_WORKSPACE_WRAPPER","");
    Ok(command)
}
