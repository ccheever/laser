use crate::fe_packet::{pack,put,Reader};
#[derive(Debug,Clone)]
pub(crate) struct ParamLine{
    pub component:String,
    pub name:String,
    pub kind:String,
    pub default:String,
    pub attrs:Vec<(String,String)>,
}
pub(crate) fn line_of(v:&serde_json::Value)->Result<ParamLine,String>{
    let mut args=Vec::new();
    pack(&mut args,v);
    let bytes=crate::fe_packet::try_write(args.len(),|dst|crate::fe::cli_line_of(&args,dst))?;
    let mut r=Reader::result(&bytes).map_err(|x|x["message"].as_str().unwrap().to_owned())?;
    Ok(ParamLine{component:r.string(),name:r.string(),kind:r.string(),default:r.string(),attrs:r.pairs()})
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
        let mut data=Vec::new();
        for field in [&p.component,&p.name,&p.kind,&p.default] {put(&mut data,field)}
        for (k,v) in &p.attrs {put(&mut data,k);put(&mut data,v)}
        crate::fe_packet::try_write(text.len(),|dst|crate::fe::cli_fe_add_line(text.as_bytes(),&names,&spans,&data,dst))?
    } else {
        crate::fe_packet::try_write(text.len(),|dst|crate::fe::cli_param_change(text.as_bytes(),&names,&spans,component.as_bytes(),name.as_bytes(),&[],&[],&[],false,dst))?
    };
    match Reader::result(&bytes) {
        Ok(r)=>Ok(String::from_utf8(r.0.to_vec()).unwrap()),
        Err(e)=>Err(e["message"].as_str().unwrap().to_owned())
    }
}
pub(crate) fn add(text:&str,p:&ParamLine)->Result<String,String>{change(text,&p.component,&p.name,Some(p))}
pub(crate) fn remove(text:&str,component:&str,name:&str)->Result<String,String>{change(text,component,name,None)}
