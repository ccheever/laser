from pathlib import Path
import os, shutil

def replace_between(src,begin,end,body):
    a=src.index(begin)
    b=src.index(end,a+len(begin))
    return src[:a]+body+"\n\n"+src[b:]

def install_owner_probes(crate, tmp):
    """Run the same lifetime and wire assertions through the group's owners."""
    from runpy import run_path
    folder = tmp / "owner_probes"
    folder.mkdir(exist_ok=True)
    for name in ("surface_js.rs", "wire.rs"):
        shutil.copyfile(crate / "src" / name, folder / name)
    install = run_path("surface/oracle/adapter/install.py")
    install["install_surface"](folder, replace_between)
    # The joined archive already exports tui_wire_message. Link only
    # the generated session ABI from the second native archive.
    run_path("surface/oracle/transport.py")["build"](tmp, "transport")
    os.environ["TUI_WIRE_READY"] = "1"
    try:
        install["install_wire"](folder)
    finally:
        del os.environ["TUI_WIRE_READY"]
    wire = folder / "wire.rs"
    source = wire.read_text()
    begin = source.index('#[link(name="messages"')
    end = source.index("}", source.index("mod messages {", begin)) + 1
    wire.write_text(source[:begin] + "use crate::tui_abi as messages;" + source[end:])

    harvest = crate / "examples/harvest.rs"
    probe = harvest.read_text()
    for module, assertion in (("surface_js", "surface_lifetime"), ("wire", "wire_live")):
        name = "owner_" + module
        test = Path("controllers/oracle", "live.rs" if module == "surface_js" else "wire_live.rs")
        signature = f"fn {assertion}() {{"
        assert test.read_text().count(signature) == 1
        probe += f'\n#[path = r#"{folder / (module + ".rs")}"#] mod {name};\n'
        probe += test.read_text().replace(signature,
            f"fn owner_{assertion}() {{\n    use {name} as {module};")
        call = f"    {assertion}();"
        assert probe.count(call) == 1
        probe = probe.replace(call, call + f"\n    owner_{assertion}();")
    harvest.write_text(probe)


def install(crate,tmp,groups):
    src=crate/"src"
    lib=src/"lib.rs"
    lib.write_text(lib.read_text()+'\n#[allow(unused_imports)]\nmod tui_abi { include!(env!("TUI_ABI")); }\n')
    os.environ["TUI_ABI"] = str(tmp/"joined.rs")
    (crate/"build.rs").write_text("""
fn main() {
    let path=std::env::var("TUI_ABI").unwrap();
    let dir=std::path::Path::new(&path).parent().unwrap();
    println!("cargo:rustc-link-search=native={}",dir.display());
    println!("cargo:rustc-link-lib=static=joined");
    println!("cargo:rerun-if-changed={}/libjoined.a",dir.display());
}
""")
    from runpy import run_path
    install_owner_probes(crate, tmp)
    surface = run_path("controllers/oracle/adapter/install.py")
    surface["install_surface"](src, replace_between)
    surface["install_wire"](src)
    for name in groups:
        installer=Path(name, "oracle/adapter/install.py")
        if name != "surface" and installer.is_file():
            run_path(str(installer))["install"](src, replace_between)
    with (crate/"examples/harvest.rs").open("a") as out:
        out.write('\n#[allow(unused_imports)] mod tui_abi { include!(env!("TUI_ABI")); }\n')
    shutil.copyfile("oracle/adapter/wake.rs",src/"wake.rs")
