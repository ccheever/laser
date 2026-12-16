"""One real K-response probe and one Rust-answer binary per adapter entry."""
from collections import Counter
from pathlib import Path
import platform
import re
import shutil
from .replies import instrument

here=Path(__file__).resolve().parent
paths={"format":"format.rs","cpu":"format/native.rs","native":"native/mod.rs"}


def catalog(src,has_crc):
    result=[]
    disabled=[]
    for group,path in paths.items():
        text=(src/path).read_text()
        names=re.findall(r"(?m)^ *(?:pub(?:\(\w+\))? )fn (\w+)", text)
        if group=="format":
            # The Unix checksum entry points live in format/native.
            # damage constructs a Rust enum. windows and publish_meter
            # are private ABI helpers with no Rust entry of their own.
            names=[n for n in names if n not in ("checksum","checksum_by","damage","windows","publish_meter")]
            names+=["work","scalar_span","default"]
        if group=="native":
            names.remove("crc32") # the second cfg is the non-Unix path
            names+=["header","crc32_eight"]
        if group=="cpu":
            names.remove("available") # CPU feature query
            names.remove("stream")    # private ABI driver
        rows=[l.split("\t",2) for l in (here/(group+".tsv")).read_text().splitlines() if not l.startswith("#")]
        assert Counter(names)==Counter(n.removesuffix('2') if n=="update2" else n for n,_,_ in rows), (group,names)
        for name,symbol,expr in rows:
            key=group+"."+name
            if (key=="cpu.update_crc32" and platform.machine() not in ("aarch64","arm64")) or (
                not has_crc and key in ("cpu.update","cpu.update_crc32","cpu.extend","cpu.crc32_instructions")):
                disabled.append(key)
                continue
            if not has_crc and name=="for_reads":
                expr="super::table_word(for_reads())" if group=="cpu" else "table_word(Wide::for_reads())"
                symbol="sw_wide_new"
            result.append((key,symbol,expr))
    return result,disabled


def module(root,source,entries,stock):
    root.mkdir(exist_ok=True)
    (root/"format").mkdir(exist_ok=True)
    (root/"native").mkdir(exist_ok=True)
    (root/"mod.rs").write_text("pub mod format; pub mod native; use exact_store_web::{Host,Options};\n"
        "mod manifest {pub const MAX_BYTES:usize=184; pub const MAX_RUNS:usize=6;}\n")
    for group,path in paths.items():
        text=(source/path).read_text()
        if group=="native":
            # Reuse the stock runs/parts types in both standalone probes.
            text=text[:text.index("mod group;")]+ "use exact_store_web::native::{parts,runs};\n"+text[text.index("pub const UNIT:"):]
            if stock:
                text=text[:text.index("pub fn validate_options")]+ "use exact_store_web::native::validate_options;\n"
            text+="\n"+(here/"images.rs").read_text()
        if group=="format":
            text=text.replace("#[cfg(test)]\n    pub(crate) fn corrupt", "    pub(crate) fn corrupt")
            field="t[0][0]" if stock else "t[0]"
            text+='\npub use native::probe as cpu_probe;\n'
            text+="fn table_word(w:Wide)->u32 {match w {Wide::Tables(t)=>"+field+",_=>unreachable!()}}\n"
        text+="\npub fn probe(id:usize)->String { match id {\n"
        for i,(name,_,expr) in enumerate(entries):
            if name.startswith(group+"."):
                text+=f'    {i} => format!("{{:?}}", {expr}),\n'
        text+="_=>unreachable!(),}}\n"
        (root/path).write_text(text)


def build(rust,tree,d,harness,target,run,has_crc):
    folder=d/"controls"
    folder.mkdir(exist_ok=True)
    src=tree/"store/web/src"
    stock=rust/"store/web/src"
    entries,disabled=catalog(src,has_crc)
    module(folder/"original",stock,entries,True)
    module(folder/"adapted",src,entries,False)
    shutil.copytree(stock/"observe",folder/"observe",dirs_exist_ok=True)
    shutil.copy(stock/"observe.rs",folder)
    shutil.copy(harness/"Cargo.lock",folder)
    bindings=instrument((d/"web.rs").read_text(),set(r[1] for r in entries))
    codec=(harness/"adapter/codec.rs").read_text().replace('include!(env!("SW_BINDINGS"));',bindings)
    lib='#![allow(dead_code,unused_imports)]\nmod observe; mod original; mod adapted;\n'+codec
    lib+=(here/"host.rs").read_text()+(here/"control.rs").read_text()
    lib+='\nconst ENTRIES:&[(&str,&str)]=&[\n'+''.join(f'("{n}","{k}"),\n' for n,k,_ in entries)+'];\n'
    for name,mod in [("reference","original"),("subject","adapted")]:
        lib+=f'pub fn {name}(id:usize)->String {{ match id {{\n'
        for i,(key,_,_) in enumerate(entries):
            fn={"format":"format::probe","cpu":"format::cpu_probe","native":"native::probe"}[key.split('.')[0]]
            lib+=f"{i}=>{mod}::{fn}(id),\n"
        lib+="_=>unreachable!(),}}\n"
    (folder/"controls.rs").write_text(lib)
    (folder/"build.rs").write_text('fn main(){println!("cargo:rustc-link-search=native={}",env!("SW_LIB"));println!("cargo:rustc-link-lib=static=web");}')
    manifest=(harness/"Cargo.toml").read_text().split("[[bin]]")[0]
    manifest+='[features]\nobserve=["exact-store-web/observe"]\n[lib]\nname="proof"\npath="controls.rs"\n'
    def binary(name,code):
        (folder/f"{name}.rs").write_text(code)
        return f'[[bin]]\nname="{name}"\npath="{name}.rs"\n'
    manifest+=binary("control_pass",f"fn main(){{for i in 0..{len(entries)} {{proof::verify(i,proof::subject)}}}}")
    for i in range(len(entries)):
        manifest+=binary(f"return_stock_{i}",f"""fn answer(id:usize)->String {{
    std::hint::black_box(proof::subject(id));
    proof::reference(id)
}}
fn main() {{proof::verify({i},answer)}}
""")
    (folder/"Cargo.toml").write_text(manifest)
    compile_args=["cargo","build","--offline","--locked","--manifest-path",folder/"Cargo.toml",
                  "--features","observe","--bins"]
    run("rung3",*compile_args,extra={"CARGO_PROFILE_DEV_DEBUG":"0"})
    log=run("rung3",target/"debug/control_pass")
    passed=log.splitlines()
    refused=[]
    for i,(name,symbol,_) in enumerate(entries):
        assert f"confirmed {name} {symbol}" in passed
        result=run("rung3",target/f"debug/return_stock_{i}",fail=True)
        assert result.strip()==f"ignored {name} {symbol}", (name,result)
        refused.append(dict(entry=name,reply=symbol))
    assert len(passed)==len(refused)
    print("R9",len(passed),"answers matched and",len(refused),"Rust substitutions refused",flush=True)
    return dict(compared=len(passed),refused=refused,inactive_platform_entries=disabled)
