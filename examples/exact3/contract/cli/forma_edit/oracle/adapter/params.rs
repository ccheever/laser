use crate::fe_packet::{pack,Reader};

// Keep K's serialized four fields and canonical attribute pairs intact.
// Only Debug needs an owned Rust view of the literals.
#[derive(Clone)]
pub(crate) struct ParamLine(pub(crate) Vec<u8>);
impl std::fmt::Debug for ParamLine {
    fn fmt(&self,f:&mut std::fmt::Formatter<'_>)->std::fmt::Result{
        let mut r=Reader(&self.0);
        let mut d=f.debug_struct("ParamLine");
        for key in ["component","name","kind","default"] { d.field(key,&r.string()); }
        let mut attrs=vec![];
        while !r.0.is_empty() {attrs.push((r.string(),r.string()));}
        d.field("attrs",&attrs).finish()
    }
}
pub(crate) fn take_line(r:&mut Reader<'_>)->ParamLine{
    let start=r.0;
    for _ in 0..4 {let n=r.word(); r.take(n as usize);}
    let mut data=start[..start.len()-r.0.len()].to_vec();
    let count=r.word();
    let attrs=r.0;
    for _ in 0..count {for _ in 0..2 {let n=r.word(); r.take(n as usize);}}
    data.extend_from_slice(&attrs[..attrs.len()-r.0.len()]);
    ParamLine(data)
}
pub(crate) fn line_of(v:&serde_json::Value)->Result<ParamLine,String>{
    let mut args=Vec::new();
    pack(&mut args,v);
    let bytes=crate::fe_packet::try_write(args.len(),|dst|crate::fe::cli_line_of(&args,dst))?;
    let mut r=Reader::result(&bytes).map_err(|x|x["message"].as_str().unwrap().to_owned())?;
    Ok(take_line(&mut r))
}

fn change(text:&str,component:&str,name:&str,p:Option<&ParamLine>)->Result<String,String>{
    let file=contract_syntax::parse(text).map_err(|e|e.message)?;
    let (mut names,mut spans)=(Vec::new(),Vec::new());
    for c in &file.components {
        names.extend(c.name.bytes());
        spans.extend([0,c.span.line,c.name.len().try_into().unwrap()]);
        for param in &c.params.list {
            names.extend(param.name.bytes());
            spans.extend([1,param.span.line,param.name.len().try_into().unwrap()]);
        }
    }
    let bytes=if let Some(p)=p {
        crate::fe_packet::try_write(text.len(),|dst|crate::fe::cli_fe_add_line(text.as_bytes(),&names,&spans,&p.0,dst))?
    } else {
        crate::fe_packet::try_write(text.len(),|dst|crate::fe::cli_param_change(text.as_bytes(),&names,&spans,component.as_bytes(),name.as_bytes(),&[],&[],&[],false,dst))?
    };
    match Reader::result(&bytes) {
        Ok(r)=>Ok(String::from_utf8(r.0.to_vec()).unwrap()),
        Err(e)=>Err(e["message"].as_str().unwrap().to_owned())
    }
}
pub(crate) fn add(text:&str,p:&ParamLine)->Result<String,String>{change(text,"","",Some(p))}
pub(crate) fn remove(text:&str,component:&str,name:&str)->Result<String,String>{change(text,component,name,None)}
