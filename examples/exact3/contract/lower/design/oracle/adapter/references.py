def apply(text):
    def replace(old,new):
        nonlocal text
        assert text.count(old)==1,old
        text=text.replace(old,new)
    replace("if whole.contains('(') || icons[band].iter().any(|i| i.name.value == whole) {",
            """if !crate::ffi::cl_theme_packages_references(0,false,icons[band].iter().any(|i|i.name.value==whole),false,false,false,false,whole.contains('('),false).unwrap() {""")
    replace("if !own(band, name) && !shared(name) {",
            "if crate::ffi::cl_theme_packages_references(1,own(band,name),false,shared(name),false,false,false,false,false).unwrap() {")
    replace("for dial in &checked.reads {","""for dial in &checked.reads {
            if !crate::ffi::cl_theme_packages_references(2,false,false,false,false,false,false,false,false).unwrap(){continue;}""")
    replace("""if tokens.contains(&whole)
                && !own(band, whole)
                && !shared(whole)
                && !checked.names.iter().any(|n| n == whole)""",
            "if crate::ffi::cl_theme_packages_references(3,own(band,whole),false,shared(whole),false,tokens.contains(&whole),checked.names.iter().any(|n|n==whole),false,false).unwrap()")
    replace("""let foreign =
                |name: &str| !own(band, name) && !own_icon(name) && !shared(name) && !sibling(name);""",
            """let foreign=|name:&str|crate::ffi::cl_theme_packages_references(4,own(band,name),own_icon(name),shared(name),sibling(name),false,false,false,set).unwrap();""")
    replace("if named && foreign(whole) && !names.iter().any(|n| *n == whole) {",
            "if crate::ffi::cl_theme_packages_references(5,own(band,whole),own_icon(whole),shared(whole),sibling(whole),named,names.iter().any(|n|*n==whole),false,set).unwrap() {")
    replace('let (app, origin) = match self.app_design(file) {',
        '''let packet=super::design_doc::sources(file);
        let sources=&packet[4..4+2*packet[3] as usize];
        let (app, origin) = match self.app_design(file) {''')
    replace('None if file.design.is_some() => return None,','None if packet[0]!=u32::MAX => return None,')
    i=text.index('        for source in file.package_designs.iter().filter(')
    j=text.index('            let package = source.package',i)
    text=text[:i]+'''        for (source,band) in file.package_designs.iter().zip(sources.chunks_exact(2)) {
            if band[1]==0 {continue;}
'''+text[j:]
    replace('self.cx.package_sources = file.package_designs.iter().map(|p| p.source_id).collect();',
        'self.cx.package_sources = sources.chunks_exact(2).map(|row|row[0]).collect();')
    return text
