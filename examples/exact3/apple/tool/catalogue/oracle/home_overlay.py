"""Exercise ancestor discovery and freezing independently on real Cargo trees."""
case="a_swapped_cargo_directory_is_refused_and_frozen_cargo_home_ignores_swaps"
entries={"ancestor":("ancestor_cargo_dir","device_inputs_tests.rs",case),
         "freeze":("freeze_cargo_home","device_inputs_tests.rs",case)}


def install(source,adapters,probes):
    first=source.index("fn ancestor_cargo_dir(")
    end=source.index("\n}",first)+2
    stock=source[first:end].replace("fn ancestor_cargo_dir(","fn at_stock_ancestor(",1)
    source=source[:first]+source[end:]
    start=source.index("    /// For an external "+chr(96)+"CARGO_HOME")
    first=source.index("    pub(super) fn freeze_cargo_home(",start)
    end=source.index("\n    }",first)+6
    freeze=source[first:end].replace("fn freeze_cargo_home(","fn at_stock_freeze(",1)
    source=source[:start]+source[end:]
    code=(adapters/"home.rs").read_text()
    if probes:
        code+="\n"+stock+"\nimpl ReadFiles {\n"+freeze+"\n}\n"
        anchor="    let workspace = fs::canonicalize(workspace).unwrap_or_else(|_| workspace.to_owned());"
        assert code.count(anchor)==1
        code=code.replace(anchor,'''    if std::env::var_os("AT_RETURN_RUST_ancestor_cargo_dir").is_some() {
        return at_stock_ancestor(workspace, cargo_home);
    }
    if std::env::var_os("AT_SKIP_ancestor").is_some() { return None; }
'''+anchor)
        call="let candidate = at_home_os(buf, n)?;"
        code=code.replace(call,'''if std::env::var_os("AT_REPLACE_ancestor").is_some() { return None; }
        '''+call)
        call="let action = at_freeze_step(phase, result, count, source.is_some(), ancestor.is_some(), &mut slot).unwrap();"
        assert code.count(call)==1
        code=code.replace(call,'''if std::env::var_os("AT_RETURN_RUST_freeze_cargo_home").is_some() {
                return self.at_stock_freeze(work);
            }
            let action = if std::env::var_os("AT_SKIP_freeze").is_some() { 1 }
                         else { at_freeze_step(phase, result, count, source.is_some(), ancestor.is_some(), &mut slot).unwrap() };
            let action = if std::env::var_os("AT_REPLACE_freeze").is_some() { 1 } else { action };''')
    return source+"\n"+code+"\n"
