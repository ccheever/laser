fn sibling_use_fix(
    mut policy: Option<&mut crate::workspace_policy::ActivePolicy>,
    error: &CompileError,
    file_path: &Path,
    file_display: &str,
    text: &str,
) -> Option<DiagnosticFix> {
    let mut span=[0;2];
    let kind=cli_k::sibling::cli_sibling_query(error.id.as_bytes(),error.message.as_bytes(),&mut span).unwrap();
    if kind==0 {return None}
    let sym=&error.message.as_bytes()[span[0]as usize..span[1]as usize];
    let dir=file_path.parent()?;
    if let Some(policy)=policy.as_ref(){
        if !dir.canonicalize().ok()?.starts_with(&policy.root){return None}
    }
    let entry=file_path.file_name()?.to_string_lossy();
    let mut rows=Vec::new();
    let mut bytes=Vec::new();
    let field=|rows:&mut Vec<u32>,bytes:&mut Vec<u8>,tag:u32,value:&str|{
        rows.extend([tag,u32::try_from(bytes.len()).unwrap(),u32::try_from(value.len()).unwrap()]);
        bytes.extend_from_slice(value.as_bytes());
    };
    for item in std::fs::read_dir(dir).ok()?.flatten(){
        let path=item.path();
        if !path.is_file(){continue}
        let Some(name)=path.file_name().and_then(|s|s.to_str()) else {continue};
        if !cli_k::sibling::cli_sibling_read(name.as_bytes(),entry.as_bytes()).unwrap(){continue}
        let Some(src)=crate::workspace_policy::read_for_diagnostics(policy.as_deref_mut(),&path) else {continue};
        let Ok(file)=contract_syntax::parse(&src) else {continue};
        let mut push=|tag:u32,s:&str|field(&mut rows,&mut bytes,tag,s);
        push(0,name);
        for u in &file.uses {push(6,&u.path)}
        for c in &file.components {push(1,&c.name)}
        for s in &file.shapes {push(2,&s.name)}
        for e in &file.enums {push(2,&e.name)}
        for s in &file.styles {push(3,&s.name)}
        for f in &file.fns {push(4,&f.name)}
        for s in &file.sources {push(4,&s.name)}
        if let Some(vn)=file.vnext(){for key in vn.enum_vocabs.keys(){push(5,key)}}
    }
    let index=cli_k::sibling::cli_sibling_select(kind,sym,entry.as_bytes(),&bytes,&rows).unwrap();
    if index==0 {return None}
    let row=&rows[(usize::try_from(index).unwrap()-1)*3..];
    let name=&bytes[row[1]as usize..][..row[2]as usize];
    let mut imports=Vec::new();
    rows.clear();
    if let Ok(file)=contract_syntax::parse(text) {
        for u in &file.uses{
            field(&mut rows,&mut imports,u.span.line,&u.path);
            for item in &u.names {
                field(&mut rows,&mut imports,0,&item.name);
                if let Some(alias)=&item.alias {field(&mut rows,&mut imports,u32::MAX,alias)}
            }
        }
    }
    let mut line=[0];
    let mut dst=vec![0;imports.len()+rows.len()*2+sym.len()+name.len()+32];
    let n=cli_k::sibling::cli_sibling_line(sym,name,&imports,&rows,&mut line,&mut dst).unwrap();
    dst.truncate(usize::try_from(n).unwrap());
    let item=crate::sources::UseLine{line:std::num::NonZeroU32::new(line[0]).map(|l|l.get()),text:String::from_utf8(dst).unwrap()};
    use_fix_to_diagnostic_fix(file_display,text,&[item])
}
