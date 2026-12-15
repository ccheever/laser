def install(replace):
    op='let (tag,n)=match self {Self::Write{data,..}=>(0,data.len()),Self::End=>(1,0),Self::Kill(_)=>(2,0)};'
    replace('process','size',op+'seam_k::seam_process_size(tag,n as u64).unwrap() as usize')
    for name,declared in [('name','false'),('declared','true')]:
        replace('process',name,op+f'crate::wire::static_text(&["write","end","kill","child.write","child.end","child.kill"],|b|seam_k::seam_process_op_name(tag,{declared},b))')
    replace('process','declared_name','''let mut buf=[0;32];
        let n=seam_k::seam_process_declared_name(kind.as_bytes(),&mut buf).unwrap();
        if n==u32::MAX {return None}
        KINDS.iter().map(|p|p.1).find(|s|s.as_bytes()==&buf[..n as usize])''')
    replace('process','process','''let mut b=vec![0;32+body.len()];
        let mut f=[0;4];
        let end=seam_k::seam_process_request(&body,stream,max_response_bytes,&mut f,&mut b).unwrap() as usize;
        let url=std::str::from_utf8(&b[f[0] as usize..f[1] as usize]).unwrap();
        Request { method:String::from_utf8(b[..f[0] as usize].to_vec()).unwrap(),
                  http:HttpScheduling::Independent{max_response_bytes:f[3]},
                  body:b[f[1] as usize..end].to_vec(),stream:f[2]&8!=0,socket:f[2]&16!=0,
                  ..Request::get(url) }''')
