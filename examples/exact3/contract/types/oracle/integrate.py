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

def overlay(run, rust, root, work, folder="integration"):
    shadow = work/folder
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
    constants=run("./constants")
    placeholder=types/"src/placeholder.rs"
    placeholder.write_text(run("./constants","empty")+(adapter/"placeholder.rs").read_text())
    records=types/"src/records.rs"
    source=records.read_text()
    record_tests=source[source.index("#[cfg(test)]\nmod tests"):]
    counts=source[source.index("#[cfg(test)]"):source.index("/// Lazily built")]
    modes=source[source.index("#[derive(Clone, Copy)]\npub(crate) enum Fields"):source.index("pub(crate) fn infer_fields")]
    records.write_text("//! Record field, constructor and update queries.\n"+
                       run("./constants","records")+counts+modes+
                       (adapter/"records.rs").read_text()+"\n"+record_tests)
    assert records.read_text().endswith(record_tests)
    url.write_text(public_types+constants+(adapter/"admit.rs").read_text()+
                   (adapter/"url.rs").read_text()+tests)
    assert url.read_text().endswith(tests)
    for f in ["frame.rs","frames.rs","sink.rs","surface_arguments.rs","literals.rs","shadows.rs","shadow_wire.rs","string_wire.rs","ph_wire.rs","rec_wire.rs"]:
        shutil.copy(adapter/f,types/"src"/f)
    strings=types/"src/strings.rs"
    source=strings.read_text()
    declaration=source[source.index("use std::collections::BTreeMap;"):source.index("impl Strings {")]
    strings.write_text(declaration+(adapter/"strings.rs").read_text())
    shutil.copy(adapter/"ty.rs",types/"src/ct_ty.rs")
    shutil.copy(adapter/"store.rs",types/"src/ct_store.rs")
    # Preserve the walker's lazy first-insert calls on the K store.
    holes=types/"src/holes.rs"
    body=holes.read_text()
    field="holes: &'b mut BTreeMap<Span, HoleInfo>,"
    assert body.count(field)==1
    body=body.replace(field,"holes: &'b mut crate::sink::store::Holes,")
    holes.write_text(body.replace("use std::collections::{BTreeMap, BTreeSet};","use std::collections::BTreeSet;"))
    uses=types/"src/uses.rs"
    body=uses.read_text()
    assert body.count("    sites.errors\n}")==1
    uses.write_text(body.replace("    sites.errors\n}","    sites.errors.into_vec()\n}"))
    # The private surface owner has a new storage type. Preserve the
    # capture decision and only change the constructor of its empty loan.
    driver=types/"src/lib.rs"
    code=driver.read_text()
    old="sink.surfaces = capture_sites.then(BTreeMap::new);"
    assert code.count(old)==1
    component=types/"src/component.rs"
    edit="Arc::make_mut(&mut self.frames[0]).names[index].2 = ty;"
    assert component.read_text().count(edit)==1
    component.write_text(component.read_text().replace(edit,"Arc::make_mut(&mut self.frames[0]).retype(index,ty);"))
    code+="\nmod ct_ty;\n"
    code=code.replace("Err(sink.errors), sink.holes","Err(sink.errors.into_vec()), sink.holes.into_map()").replace("let holes = sink.holes;","let holes = sink.holes.into_map();").replace("prefer_call_sites(sink.errors,","prefer_call_sites(sink.errors.into_vec(),")
    driver.write_text(code.replace(old,"sink.surfaces = capture_sites.then(SurfaceArguments::default);"))
    return shadow

def baseline(run,rust,work,packages):
    # Compare the identities and outcomes, including host-specific ignores.
    out=run("cargo","test","--offline","--locked",*[x for pkg in packages for x in ("-p",pkg)],cwd=rust)
    (work/"original.log").write_text(out)
    return outcomes(out)

def outcomes(out):
    results=re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored",out)
    cases=sorted(re.findall(r"(?m)^test (.+) \.\.\. (ok|ignored)\b",out))
    assert results and cases
    assert sum(int(p)+int(i) for p,i in results)==len(cases)
    return cases

def integrate(run, rust, root, work, info):
    shadow = overlay(run, rust, root, work)
    packages=["contract-types","contract-analyze","contract-lower"]
    expected=baseline(run,rust,work,packages)
    actual=[]
    library = work/"libct_ffi.rlib"
    os.environ["RUSTFLAGS"] = os.environ["RUSTDOCFLAGS"] = f"-Ldependency={work} --extern ct_ffi={library}"
    for pkg in packages:
        log = run("cargo","test","--offline","--locked","-p",pkg,cwd=shadow)
        (work/(pkg+".log")).write_text(log)
        results = re.findall(r"test result: ok\. (\d+) passed; 0 failed; (\d+) ignored",log)
        passed,ignored = map(sum,zip(*[(int(p),int(i)) for p,i in results]))
        actual.extend(outcomes(log))
        if pkg=="contract-lower":
            assert "an_origin_is_the_literal_head_of_the_url ... ok" in log
        info[pkg] = dict(passed=passed,ignored=ignored)
        print(pkg, info[pkg])
    assert sorted(actual)==expected, "original and adapted Rust case outcomes differ"
