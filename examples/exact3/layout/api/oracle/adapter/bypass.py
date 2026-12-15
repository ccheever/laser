"""Return zero before entering K at one Rust binding at a time."""
import os
import re
import shutil
import subprocess
from run import API, OUT, RUST, run, rust

# The caller cannot see backing allocations or the two private views.
# Inspect them in a separate audit copy with the test projection enabled.
PAGES="""
pub fn audit_storage() {
    let mut pages=Pages::default();
    let key=NodeKey {index: 17, generation: 0};
    pages.insert(key, 7u32);
    assert_eq!(pages.directory_chunks(),1);
    assert_eq!(pages.nodes().collect::<Vec<_>>(),vec![(key, &7)]);
    assert_eq!(pages.remove(&key),Some(7));
    assert!(pages.values.is_empty() && pages.spare.is_empty());
    crate::no_std_collections::audit_reserve();
}
"""
MAP="""
pub(crate) fn audit_reserve() {
    let mut map=HashMap::<u32,u32>::new();
    map.reserve(17);
    assert!(map.entries.len()>17);
}
"""
HOOK="""
fn skip(name: &str) -> bool {
    static KEY: std::sync::OnceLock<String>=std::sync::OnceLock::new();
    static HIT: std::sync::Once=std::sync::Once::new();
    if KEY.get_or_init(|| std::env::var("LA_SKIP_K").unwrap())!=name {return false;}
    HIT.call_once(|| eprintln!("bypass {name}"));
    true
}
"""


def inject(src, binding):
    calls=sorted({name for path in src.rglob("*.rs")
                  for name in re.findall(r"\blayout_k::(la_\w+)\(",path.read_text())})
    assert calls
    for name in calls:
        pattern=rf"^pub fn {name}\([^{{]+\{{"
        body=f'\n    if crate::skip("{name}") {{return Ok(0);}}'
        binding,n=re.subn(pattern,lambda m:m[0]+body,binding,flags=re.M)
        assert n==1,(name,n)
    return binding+HOOK,calls


def check(work):
    folder=OUT/"bypass"
    folder.mkdir(exist_ok=True)
    src=folder/"src"
    shutil.copytree(work/"layout/api/src",src,dirs_exist_ok=True)
    binding,calls=inject(src,(OUT/"joined.rs").read_text())
    (folder/"binding.rs").write_text(binding)
    with (src/"pages.rs").open("a") as out:
        out.write(PAGES)
    lib=src/"lib.rs"
    needle="pub mod no_std_collections {"
    assert lib.read_text().count(needle)==1
    lib.write_text(lib.read_text().replace(needle,needle+MAP)+"\npub use pages::{audit_storage, AcceptedRoots, HeldCounts};\n")

    driver=API/"oracle/adapter/bypass.rs"
    flags=rust()
    run("rustc",*flags,driver,"-o",folder/"stock",cwd=RUST)
    ref=run(folder/"stock",capture=True)
    assert ref.strip()
    run("rustc","--edition=2024","--crate-type=rlib","--crate-name=layout_k",
        folder/"binding.rs",f"-Lnative={OUT}","-lstatic=joined","-o",folder/"liblayout_k.rlib",cwd=RUST)
    run("rustc",*rust(library="exact_layout_unit",edition=2021),"--crate-type=rlib","--crate-name=exact_layout",
        "--cfg","test","-Aunused","-Adead_code","--extern",f"layout_k={folder}/liblayout_k.rlib",
        lib,"-o",folder/"libexact_layout.rlib",cwd=RUST)
    run("rustc","--edition=2024","-Cpanic=abort","--cfg","bypass",f"-Ldependency={folder}",
        "--extern",f"exact_layout={folder}/libexact_layout.rlib",
        *[arg for arg in flags if arg.startswith("-Ldependency=")],
        driver,"-o",folder/"adapted",cwd=RUST)
    results={}
    for name in ["",*calls]:
        p=subprocess.run([folder/"adapted"],env={**os.environ,"LA_SKIP_K":name},
                         capture_output=True,text=True,timeout=60)
        if not name:
            assert p.returncode==0 and p.stdout==ref,(p.stderr,ref,p.stdout)
            continue
        assert f"bypass {name}" in p.stderr.splitlines(),(name,p.stderr)
        if p.returncode:
            assert "panicked at" in p.stderr,(name,p.stderr)
            results[name]="panic"
        else:
            assert p.stdout!=ref,("bypass survived",name)
            results[name]="output"
        print("adapter bypass",name,results[name],flush=True)
    return results
