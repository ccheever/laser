from pathlib import Path
import json, shutil, os

def compare(run,work,src,count=1_000_000):
    original=src.read_text()
    a=original.index("pub(super) fn artifact_archive(")
    b=original.index("\n}",a)+2
    (work/"artifact_reference.rs").write_text(original[a:b].replace("pub(super) fn","fn"))
    def part(start,end):
        at=original.index(start)
        return original[at:original.index(end,at)]
    fields=part("pub struct CoreArchivePlan","impl CoreArchivePlan")
    names=[line.split()[1][:-1] for line in fields.splitlines() if ": bool," in line]
    assert names==["development","images","worlds","tier2","gestures","tier2_stress_lab","literal_colours",
        "debug_info","appkit_host","mac_reader","host_requires_std","ibex_carrier","app_modules",
        "app_module_views","worker_haptics","clipboard_writer","bar_menus","date_picker","select_control"]
    fixture="fn fixture(c:&str,p:&str,f:u32)->CoreArchivePlan { CoreArchivePlan { catalogue:c.into(),piece:p.into(),"
    fixture+="".join(f"{n}:f&(1<<{i})!=0," for i,n in enumerate(names))
    fixture+="mac_store:(f&(1<<19)!=0).then(PathBuf::new),..Default::default()} }"
    (work/"generated.rs").write_text(part("const FIX:","/// What a build holds").replace("pub(super) enum","enum")
        +"impl Selected {"+part("    pub(super) fn named(","    /// Whether the product links").replace("pub(super) fn","fn")+"}\n"
        +part("fn package_for(","/// The directory, under a product")
        +"#[derive(Default)]\n"+part("pub struct CoreArchivePlan","/// Build the exact `cargo rustc` arguments")
        +fixture+Path("oracle/generated.rs").read_text())
    shutil.copyfile("oracle/streams.rs",work/"streams.rs")
    messages=run("cargo","build","--offline","--locked","--release","-p","serde_json","--message-format=json",
                 cwd=Path(os.environ["RUST_TREE"]),log="serde.log")
    rows=[json.loads(x) for x in messages.splitlines()]
    libs=[Path(f) for x in rows if x.get("reason")=="compiler-artifact" for f in x["filenames"] if f.endswith(".rlib")]
    lib,=[p for p in libs if p.name.startswith("libserde_json")]
    args=[f"-Ldependency={p}" for p in sorted(set(x.parent for x in libs))]
    run("rustc","-Awarnings","--edition=2021","-O","-Cpanic=abort","-Clto","streams.rs","--extern",f"serde_json={lib}",*args,
        "-L",".","-lstatic=coreport","-o","streams",log="streams.build")
    n,matched,edits,admitted,minimal,invalid,deep=map(int,run("./streams",count,log="streams.log").split())
    assert n==count and 0<admitted<n and 0<minimal<n and 0<matched<n and edits>0
    return dict(streams=n,matched=matched,insertions=edits,admission=n,admitted=admitted,named=n,no_std=n,minimal=minimal,invalid_bytes=invalid,depths=deep,seed="0x9417c25f")
