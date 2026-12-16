from .runtime import part, section

def publication(src,replace):
    src=section(src,'        let bytes = plan.encode();','        Ok(Self {','''        let (declarations,locations)=inspect_map(&plan,map,false,|_|unreachable!())?;
''')
    src=src.replace('locations: Rc::new(Locations { table, uses }),','locations:Rc::new(locations),')
    src=replace(src,'replace_design_plan',part('replace'))
    for replay in ('false','true'):
        start=src.index('    pub(super) fn edit_design_token(' if replay=='false' else '    pub fn replay_design_token(')
        a=src.index('        let Some(dev)',start)
        b=src.index('        let edit =',a)
        src=src[:a]+'''        let dev=self.inspect.dev.as_ref();
        let mode=k::ce_replay_design_token(dev.is_some(),'''+replay+''',dev.is_some_and(|d|d.locations.uses.is_some())).unwrap();
        if mode==0{return Err(Verdict::AppRefused)}
        let entry=dev.unwrap().directory.join("app.contract");
        let publish=|plan:Plan,map:SourceMap|->Result<(),String>{
            let (_,locations)=inspect_map(&plan,&map,true,|bytes|self.replace_design_plan(bytes))?;
            if let Some(dev)=self.inspect.dev.as_mut(){dev.locations=Rc::new(locations)}
            Ok(())
        };
'''+src[b:]
    src=src.replace('let edit = if development {','let edit = if mode==1 {')
    src=src.replace('files: Vec<PathBuf>', 'files: InspectPaths').replace('files: &mut Vec<PathBuf>', 'files: &mut InspectPaths')
    src=src.replace('files: Vec::new()', 'files: InspectPaths::default()').replace('let mut files = Vec::new()', 'let mut files = InspectPaths::default()')
    src=section(src,'    let index = files','    Source {','    let index=files.put(path);\n')
    src=src.replace('std::fs::read_to_string(dev.directory.join(file))','std::fs::read(dev.directory.join(file))').replace('ce_source_place(text.as_bytes(),','ce_source_place(&text,')
    src=section(src,'        Err(format!(\n            "{file}: the source differs', '    }\n\n    /// Read and reset', '''
        let mut bytes=vec![0;file.len()+80];
        let n=k::ce_inspect_revision_error(file.as_bytes(),&mut bytes).unwrap();
        bytes.truncate(n.try_into().unwrap());
        Err(String::from_utf8(bytes).unwrap())
''')
    src+='\n'+part('paths')
    src=src.replace('p.strip_prefix(&dev.directory)\n                    .unwrap_or(p)','inspect_relative(&dev.directory,p)')
    src=src.replace('file\n            .strip_prefix(&dev.directory)\n            .unwrap_or(file)','inspect_relative(&dev.directory,file)')
    return src+'\n'+part('maps')
