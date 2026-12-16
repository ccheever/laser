from pathlib import Path
import os, shutil
root = Path(os.environ["RUST_TREE"]).resolve()
work = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / "tui" / "stock"
crate = work / 'host/tui-stub'
def prepare():
    # Keep Cargo's locked dependency graph. Only this package gets a private copy.
    for rel, skip in [("", "host"), ("host", "tui-stub")]:
        (work / rel).mkdir(exist_ok=True, parents=True)
        for p in (root / rel).iterdir():
            if p.name not in (skip, "target", ".git") and not (work / rel / p.name).is_symlink():
                (work / rel / p.name).symlink_to(p)
    if crate.exists():
        shutil.rmtree(crate)
    shutil.copytree(root / 'host/tui-stub', crate, dirs_exist_ok=True)
    (crate / "src/lib.rs").touch()
    (crate / 'examples').mkdir(exist_ok=True)
    harvest = Path("oracle/harvest.rs").read_text() + "\n" + Path("surface/oracle/harvest.rs").read_text()
    harvest += "\n" + Path("surface/oracle/args.rs").read_text()
    harvest += "\n" + Path("oracle/retire.rs").read_text()
    harvest += "\n" + Path("serve/oracle/stub_live.rs").read_text()
    for probe in ("live","wire_live"):
        harvest += "\n" + Path("controllers/oracle",probe+".rs").read_text()
    assert harvest.count("    native_errors();") == 1
    harvest = harvest.replace("    native_errors();","    native_errors();\n    retirement_trace();\n    surface_lifetime();\n    wire_live();\n    serve_stub_live();")
    (crate / "examples/harvest.rs").write_text(harvest)
if __name__ == "__main__":
    prepare()
