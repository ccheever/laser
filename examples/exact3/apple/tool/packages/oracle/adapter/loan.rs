fn package_job(mode:u8,input:&[u8])->Result<Vec<u8>,String>{
    super::bridge::write(|dst|super::bridge::ffi::at_packages_job(mode,input,dst))
}

fn initial_flags(plan:&Plan)->Result<u8,String>{
    let mut modules=Vec::new();
    let mut data=Vec::new();
    for row in &plan.modules {super::bridge::field(&mut modules,plan.str(row.package));}
    provider_bytes(&mut data,&modules);
    for row in &plan.views {super::bridge::field(&mut data,plan.str(row.package));}
    Ok(package_job(0,&data)?[0])
}

fn emit_maps(result:&mut Packages,purposes:&[u8],callbacks:&[u8],receipt:Option<Vec<u8>>)->Result<(),String>{
    let mut legacy=Vec::new();
    for p in &result.legacy {provider_bytes(&mut legacy,p.as_os_str().as_encoded_bytes());}
    let mut routes=Vec::new();
    for (k,v) in &result.routes{
        super::bridge::field(&mut routes,k);
        super::bridge::field(&mut routes,v);
    }
    let mut loan=Vec::new();
    for col in [&result.provider_rows[..],&result.operations,result.commands.as_bytes(),
                result.bindings.as_bytes(),&legacy,purposes,&routes,callbacks,
                result.lock.as_os_str().as_encoded_bytes(),receipt.as_deref().unwrap_or_default(),
                result.graph.bytes(),result.legacy_root.as_deref().unwrap_or(Path::new("")).as_os_str().as_encoded_bytes()] {
        provider_bytes(&mut loan,col);
    }
    let mode=16+u8::from(result.calls)+2*u8::from(result.views)+4*u8::from(receipt.is_some())+8*u8::from(result.legacy_root.is_some());
    let answer=package_job(mode,&loan)?;
    result.calls=answer[0]!=0;
    result.views=answer[1]!=0;
    let mut cursor=&answer[2..];
    for out in [&mut result.purposes,&mut result.routes]{
        let mut data=super::bridge::take(&mut cursor);
        out.clear();
        while !data.is_empty(){
            out.insert(next_text(&mut data).into(),next_text(&mut data).into());
        }
    }
    let mut schemes=super::bridge::take(&mut cursor);
    while !schemes.is_empty(){result.callbacks.insert(next_text(&mut schemes).into());}
    if !cursor.is_empty(){result.receipt=Some(super::bridge::take(&mut cursor).to_owned());}
    Ok(())
}

impl Build<'_>{
    fn application_flags(&self,separate:bool,flags:&[String])->Result<(bool,bool,Vec<String>),String>{
        let mut data=vec![];
        for path in [self.out,self.cache,self.resources]{provider_bytes(&mut data,path.as_os_str().as_encoded_bytes());}
        for v in [self.sdk,self.sdk_name,self.triple]{super::bridge::field(&mut data,v);}
        for flag in flags{super::bridge::field(&mut data,flag);}
        let answer=package_job(4+u8::from(self.clipboard)+2*u8::from(separate),&data)?;
        Ok((answer[0]!=0,answer[1]!=0,super::bridge::strings(&answer[2..])))
    }
}
