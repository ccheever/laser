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
    return text
