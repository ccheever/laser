def install(src):
    p=src/'theme.rs'
    s=p.read_text().replace('if let (Some(_), Some(theme)) = (&file.design, &file.theme) {','''let packet=design_doc::sources(file);
        let source=crate::ffi::cl_theme_design(packet[0]!=u32::MAX,packet[1]!=u32::MAX).unwrap();
        if source==3 {
            let theme=file.theme.as_ref().unwrap();''')
    i=s.index('        if let Some(d) = &file.design {',s.index('    fn app_design('))
    j=s.index('            let origin',i)
    s=s[:i]+'''        if source==0 {return None;}
        if source>=2 {
            let d=file.design.as_ref().unwrap();
'''+s[j:]
    s=s.replace('let origin = Origin::File(d.source_id);','let origin = Origin::File(packet[2]);')
    i=s.index('        let found = self.design(file).or_else(')
    j=s.index('        let Some((mut design, origin))',i)
    s=s[:i]+'''        let merged=self.design(file);
        let found=match crate::ffi::cl_declare_theme(merged.is_some(),params.len().try_into().unwrap()).unwrap(){
            1=>merged,
            2=>Some((forma::Design::default(),Origin::Inline(Vec::new()))),
            0=>None,
            _=>unreachable!()
        };
'''+s[j:]
    p.write_text(s)
    p=src/'theme/scheme.rs'
    s=p.read_text()
    i=s.index('    let design = match')
    j=s.index('    // Folded with',i)
    p.write_text(s[:i]+'''    let packet=super::design_doc::sources(file);
    let design=match crate::ffi::cl_theme_design(packet[0]!=u32::MAX,packet[1]!=u32::MAX).unwrap(){
        1=>inline_design(file.theme.as_ref().unwrap()),
        2|3=>match forma::parse(&file.design.as_ref().unwrap().text) {
            Ok(d)=>d,
            Err(_)=>return Vec::new()
        },
        _=>return Vec::new()
    };
'''+s[j:])
