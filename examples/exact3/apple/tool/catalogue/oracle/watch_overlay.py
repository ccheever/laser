"""Replace DirWatch, keeping the complete original only for substitution probes."""
entries={"watch":("watch","device_inputs_tests.rs",
                  "a_swapped_cargo_directory_is_refused_and_frozen_cargo_home_ignores_swaps")}


def install(source,adapters,probes):
    first=source.index("struct DirWatch {")
    end=source.index("/// The files a resident key reads",first)
    code=(adapters/"watch.rs").read_text()
    if probes:
        stock=source[first:end].replace("DirWatch","AtOriginalWatch")
        code=code.replace("struct DirWatch {","struct DirWatch {\n    original: AtOriginalWatch,")
        code=code.replace("            owner: aw::at_dir_watch_new","            original: AtOriginalWatch::default(),\n            owner: aw::at_dir_watch_new")
        for name in ("watch","watch_symlink","first_changed"):
            i=code.index("\n",code.index("    fn "+name+"("))+1
            arg="" if name=="first_changed" else "path"
            code=code[:i]+'        if std::env::var_os("AT_RETURN_RUST_watch").is_some() { return self.original.'+name+"("+arg+"); }\n"+code[i:]
        i=code.index("            let action = aw::at_watch_install(")
        j=code.index(";",i)
        call=code[i+len("            let action = "):j]
        code=code[:i]+'''            let action = if std::env::var_os("AT_SKIP_watch").is_some() { 1 }
                         else { '''+call+''' };
            let action = if std::env::var_os("AT_REPLACE_watch").is_some() { 1 } else { action }'''+code[j:]
        code+="\n"+stock
    return source[:first]+code+"\n"+source[end:]
