"""Run only the original compile-only case. No test that leases a device is selected."""
import os
from pathlib import Path
import subprocess
import sys

work=Path(os.environ["AT_WORK"]).resolve()
root=Path(__file__).resolve().parents[2]
tree=work/"exact3"


def setup():
    if not tree.exists():
        subprocess.run([sys.executable,"-B","oracle/workspace.py"],cwd=root,check=True)
    assert (work/".controls-workspace").is_file()
    for name in ["src/build.rs","src/admit.rs","tests/native_bar_identifiers.rs"]:
        path=Path("apple/tool")/name
        assert (tree/path).read_bytes()==(Path(os.environ["RUST_TREE"])/path).read_bytes()
    home=work/"home"
    home.mkdir(exist_ok=True)
    env=dict(os.environ)
    env.setdefault("RUSTUP_HOME",str(Path.home()/".rustup"))
    env.setdefault("CARGO_HOME",str(Path.home()/".cargo"))
    env.update(HOME=str(home),CFFIXED_USER_HOME=str(home),SWIFTC_MAXIMUM_DETERMINISM="1",
               CLANG_MODULE_CACHE_PATH=str(home/"clang"),SWIFT_MODULECACHE_PATH=str(home/"swift"))
    return env


if __name__=="__main__":
    env=setup()
    name="test_identifiers_fixture_compiles_for_ios_in_development_and_release"
    with (work/"bar-fixture.log").open("w") as log:
        status=subprocess.call(["cargo","test","--offline","--locked","--jobs","1","-p","exact-apple-tool",
                                "--test","native_bar_identifiers","--","--test-threads=1","--exact",name],
                               env=env,cwd=tree,stdout=log,stderr=subprocess.STDOUT)
    text=(work/"bar-fixture.log").read_text()
    print(status,text[-1150:],flush=True)
    assert status==0 and "test result: ok. 1 passed" in text
