"""Link a shadow workspace in scratch. Leave all reference files intact."""
from pathlib import Path
import os
import re
import shutil

def mirror(path, dst, skip):
    dst.mkdir(exist_ok=True)
    for item in path.iterdir():
        link = dst/item.name
        if item.name not in skip and not link.is_symlink():
            link.symlink_to(item)

def overlay(run, rust, root, work):
    shadow = work/"integration"
    mirror(rust,shadow,{"contract","Cargo.lock","Cargo.toml","target"})
    for name in ["Cargo.lock","Cargo.toml"]:
        shutil.copy(rust/name,shadow/name)
    mirror(rust/"contract",shadow/"contract",{"types"})
    types = shadow/"contract/types"
    shutil.copytree(rust/"contract/types",types)
    library = work/"libct_ffi.rlib"
    adapter = root/"oracle/adapter"
    run("rustc","--edition=2021",adapter/"constants.rs","--extern",f"ct_ffi={library}",
        "-o",work/"constants",cwd=rust)
    url = types/"src/url.rs"
    source = url.read_text()
    public_types = source[source.index("/// The HTML/SVG"):source.index("/// Validates RFC")]
    tests = source[source.index("#[cfg(test)]"):]
    url.write_text(public_types+run("./constants")+(adapter/"admit.rs").read_text()+
                   (adapter/"url.rs").read_text()+tests)
    assert url.read_text().endswith(tests)
    for f in ["frame.rs","frames.rs"]:
        shutil.copy(adapter/f,types/"src"/f)
    return shadow

def integrate(run, rust, root, work, info):
    shadow = overlay(run, rust, root, work)
    library = work/"libct_ffi.rlib"
    os.environ["RUSTFLAGS"] = os.environ["RUSTDOCFLAGS"] = f"-Ldependency={work} --extern ct_ffi={library}"
    for pkg, count, skip in [("contract-types",78,0),("contract-analyze",2,0),("contract-lower",205,3)]:
        log = run("cargo","test","--offline","--locked","-p",pkg,cwd=shadow)
        (work/(pkg+".log")).write_text(log)
        results = re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored",log)
        passed,ignored = map(sum,zip(*[(int(p),int(i)) for p,i in results]))
        assert (passed,ignored)==(count,skip),log[-1000:]
        if pkg=="contract-lower":
            assert "an_origin_is_the_literal_head_of_the_url ... ok" in log
        info[pkg] = dict(passed=passed,ignored=ignored)
        print(pkg, info[pkg])
