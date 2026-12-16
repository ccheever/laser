fn k_command(root:&Path,target:&str,out_dir:&Path,link:bool)->Result<Vec<String>> {
    let bytes=k::bytes(|d|k::at_sdui_command(root.as_os_str().as_encoded_bytes(),target.as_bytes(),out_dir.as_os_str().as_encoded_bytes(),d));
    let mut args=k::frames(&bytes).into_iter().map(k::path);
    let mut cmd=Command::new(args.next().unwrap());
    cmd.env(k::host_key(4),args.next().unwrap()).args(args).stderr(std::process::Stdio::inherit());
    let (status,reply)=match cmd.output() {
        Err(e)=>(1,e.to_string().into_bytes()),
        Ok(o) if !o.status.success()=>(2,o.stdout),
        Ok(o)=>(0,o.stdout),
    };
    let mut text=vec![0;reply.len().saturating_mul(3).min(u32::MAX as usize)];
    let mut scratch=vec![0;text.len()];
    let (bad,result)=k::publish(|d|k::at_sdui_result(status,target.as_bytes(),&reply,link,&mut text,&mut scratch,d));
    if bad{return Err(k::text(&result).into())}
    Ok(k::frames(&result).into_iter().map(k::text).collect())
}
