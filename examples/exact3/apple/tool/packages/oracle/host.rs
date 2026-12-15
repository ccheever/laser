#[cfg(test)]
pub(super) fn host_vectors() -> Vec<(Vec<u8>,Vec<u8>)> {
    use super::bridge::field;
    let folder=tempfile::tempdir().unwrap();
    let out=folder.path();
    let name=out.display().to_string();
    for module in ["ExactModules","ExactAppModules","ExactRegistration"]{
        fs::write(out.join(format!("{module}.swiftinterface")),module).unwrap();
    }
    let mut result=vec![];
    let spelled=format!("/{name}//./");
    let other=format!("{name}1");
    for flags in [vec![],vec!["-I",&name],vec!["-I","other","-I",&name,"-I"],vec!["-I","-I",&name,"-I",&name],vec!["-I",""],vec!["-I",&spelled],vec!["-I",&other]]{
        let mut args=strings(&["swiftc","-cache-compile-job"]);
        args.extend(strings(&flags));
        let sources=if args.last().unwrap()=="-I"{vec![out.to_owned()]}else if flags.is_empty(){vec![]}else{vec![PathBuf::from("A path.swift"),PathBuf::from("Other.swift")]};
        let (command,path)=host_command(out,&args,&sources).unwrap();
        let mut input=u32::try_from(args.len()).unwrap().to_le_bytes().to_vec();
        for v in [&name,&out.join("HostAPI").display().to_string(),&path.display().to_string()]{
            field(&mut input,&v.replace(&name,"/work"));
        }
        for v in args{field(&mut input,&v.replace(&name,"/work"));}
        for src in sources{field(&mut input,&src.to_str().unwrap().replace(&name,"/work"));}
        let mut output=vec![];
        for v in command{field(&mut output,&v.replace(&name,"/work"));}
        result.push((input,output));
    }
    result
}
