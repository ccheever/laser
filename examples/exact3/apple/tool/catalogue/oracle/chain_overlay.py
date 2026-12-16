"""Probe the actual directory and symlink swap test."""
entries={"chain":("watch_config_chain","device_inputs_tests.rs",
                  "a_swapped_cargo_directory_is_refused_and_frozen_cargo_home_ignores_swaps")}


def install(source,adapters,probes):
    start=source.index("    /// Watches every directory and symlink along")
    first=source.index("    fn watch_config_chain(",start)
    end=source.index("\n    }",first)+6
    body=source[first:end]
    code=(adapters/"chain.rs").read_text()
    if probes:
        code+="\nimpl ReadFiles {\n"+body.replace("fn watch_config_chain(","fn at_stock_chain(",1)+"\n}\n"
        call='let action = at_chain_step(phase, kind, raw, &mut state).expect("K chain step");'
        assert code.count(call)==1
        code=code.replace(call,'''if std::env::var_os("AT_RETURN_RUST_watch_config_chain").is_some() {
                return self.at_stock_chain(path);
            }
            let action = if std::env::var_os("AT_SKIP_chain").is_some() { 7 }
                         else { at_chain_step(phase, kind, raw, &mut state).unwrap() };
            let action = if std::env::var_os("AT_REPLACE_chain").is_some() { 7 } else { action };''')
    return source[:start]+source[end:]+"\n"+code+"\n"
