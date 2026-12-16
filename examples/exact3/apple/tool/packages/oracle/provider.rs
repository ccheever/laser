#[cfg(test)]
pub(super) fn oracle_surface(schema:&exact_module_schema::ModuleSchema,id:&str,module:String,stem:String,target:Target,names:Vec<String>)->Vec<u8>{
    let access=local::AppleAccess{names,purposes:Default::default(),schemes:Default::default()};
    let app=Path::new("");
    let slug="";
    let mut result=Packages::default();
    ORACLE_BODY
    let mut dst=vec![result.views as u8,result.calls as u8];
    for v in [bindings,result.bindings,result.commands]{super::bridge::field(&mut dst,&v);}
    let mut paths=vec![];
    for path in sources {
        super::bridge::field(&mut paths,path.strip_prefix(&folder).unwrap().to_str().unwrap());
    }
    dst.extend(u32::try_from(paths.len()).unwrap().to_le_bytes());
    dst.extend(paths);
    for op in result.operations{
        for v in [op.key,op.module,op.name,op.grants]{super::bridge::field(&mut dst,&v);}
    }
    dst
}
