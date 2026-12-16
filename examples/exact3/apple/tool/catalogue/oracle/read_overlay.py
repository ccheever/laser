"""Exercise watched reads without changing device input tests."""
entries={
    "cfg_read":("read","device_inputs_tests.rs","a_swapped_cargo_directory_is_refused_and_frozen_cargo_home_ignores_swaps"),
    "configured":("configured","device_inputs_tests.rs","a_configuration_only_cargo_read_is_refused"),
    "unchanged":("unchanged","device_inputs_tests.rs","a_refused_resident_build_leaves_no_reusable_intermediates"),
}


def install(source,adapters,probes):
    code=(adapters/"read_policy.rs").read_text()
    for key,(name,_,_) in entries.items():
        signature="    pub(super) fn "+name+"("
        first=source.index(signature,source.index("impl ReadFiles {"))
        end=source.index("\n    }",first)+6
        stock=source[first:end].replace("fn "+name+"(","fn at_stock_"+name+"(",1)
        if name=="configured": first=source.index("    /// Each configuration file Cargo loaded")
        source=source[:first]+source[end:]
        if not probes:
            continue
        start=code.index("\n",code.index(signature))+1
        param={"read":"path","unchanged":"","configured":"loaded"}[name]
        fallback=f'        if std::env::var_os("AT_RETURN_RUST_{name}").is_some() {{ return self.at_stock_{name}({param}); }}\n'
        code=code[:start]+fallback+code[start:]+"\nimpl ReadFiles {\n"+stock+"\n}\n"
        var,bad={"read":("action",0),"configured":("step",1),"unchanged":("mut step",7)}[name]
        first=code.index("let "+var+" = ",start)
        end=code.index(";",first)
        call=code[first+len("let "+var+" = "):end]
        replaced=f'if std::env::var_os("AT_SKIP_{key}").is_some() {{ {bad} }} else {{ {call} }}'
        indent=code[code.rindex("\n",0,first)+1:first]
        varname=var.split()[-1]
        code=code[:first]+f'let {varname} = {replaced};\n{indent}let {var} = if std::env::var_os("AT_REPLACE_{key}").is_some() {{ {bad} }} else {{ {varname} }}'+code[end:]
    return source+"\n"+code+"\n"
