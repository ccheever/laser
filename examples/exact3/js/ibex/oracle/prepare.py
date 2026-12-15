from pathlib import Path
import os, shutil, subprocess

lane = Path(os.environ["LANE_ROOT"])
work = lane / "scratch"
overlay = work / "overlay"
src = overlay / "js/ibex/src"


def reset():
    (src.parent / "build.rs").unlink(missing_ok=True)
    if not overlay.exists():
        subprocess.run(["cp", "-cR", lane / "rust", overlay], check=True)
    shutil.copytree(lane / "rust/js/ibex/src", src, dirs_exist_ok=True)


def harvest():
    reset()
    inputs = (src / "wire/string_tests.rs").read_text()
    inputs = inputs.replace("    let frame =", """
    let (raw, wide, _, _) = unsafe {
        ibex_vm::string::string_parts(&vm.heap, value.as_ptr().unwrap())
    };
    capture(raw, wide);
    let frame =""").replace("    for limit in [expected.", """
    capture(&raw, true);
    for limit in [expected.""")
    (src / "wire/harvest.rs").write_text(inputs + Path("oracle/harvest.rs").read_text())
    with (src / "wire.rs").open("a") as f:
        print("#[cfg(test)] mod harvest;", file=f)


if __name__ == "__main__":
    harvest()


def adapt(abi):
    reset()
    with (src / 'lib.rs').open('a') as f:
        print(f'#[path="{abi}/ibx.rs"] mod k;', file=f)
        print(f'#[link(name="ibx",kind="static")] unsafe extern "C" {{}}', file=f)
    shutil.copy('oracle/adapter/strings.rs', src / 'wire/strings.rs')
    (src.parent / "build.rs").write_text(
        'fn main() {println!("cargo:rustc-link-search=native=' + str(abi) + '");}\n')
