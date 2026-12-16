from pathlib import Path
import os, re, shutil, sys, hashlib
from check import run, work, src

adapter=src/"oracle/adapter"

def bindings():
    for name, libs in [("syntax_ffi",["syntax"]),("cli_k",["order","turn","publisher","publish_seams"])]:
        text=""
        for n in libs:
            body=(work/f"abi/{n}.rs").read_text()
            for target in ["cli_preflight_cases_order","cli_preflight_cases_warnings","cli_preflight_cases_step","cs_lex","cli_publish_plan_output"]:
                if f"pub fn {target}(" not in body: continue
                pos=body.index(f"pub fn {target}(")
                end=body.index("\n}",pos)
                site="LaserError::from_status(st)?;"
                assert site in body[pos:end]
                call=f'if let Some(dir)=std::env::var_os("PF_TRACE") {{ let _ = std::fs::File::create(std::path::Path::new(&dir).join("{target}")); }}'
                body=body[:pos]+body[pos:end].replace(site,site+call)+body[end:]
            text+=f'mod {n} {{ {body} }}\n'
            for function in re.findall(r'^pub fn (\w+)\(', (work/f"abi/{n}.rs").read_text(),re.M):
                if function=="from_status": continue
                text+=f'pub use {n}::{function};\n'
        (work/f"{name}.rs").write_text(text)
        run("rustc","--edition=2024","--crate-type=rlib","-O",f"{name}.rs","-L","native=.",
            *[arg for lib in libs for arg in ("-l","static="+lib)],"-o",f"lib{name}.rlib")

def stage():
    bindings()
    rust=Path(os.environ["RUST_TREE"]).resolve()
    publish=src.parent/"publish"
    sys.path.insert(0,str(publish/"oracle"))
    from adapter.install import host_publication
    tree=work/"work"
    # Preserve Cargo's dependency cache. Replace every adapted source
    # from stock before installing this run's bindings.
    def exclude(root,names):
        return [name for name in names if name in (".git","target","node_modules")
                or (Path(root)/name).is_symlink()]
    shutil.copytree(rust,tree,dirs_exist_ok=True,ignore=exclude)
    run("python3","-B",src.parents[1]/"syntax/oracle/adapter/install.py")
    cli=tree/"contract/cli/src"
    path=cli/"publication.rs"
    stock=path.read_text()
    tests=stock[stock.index("#[cfg(test)]\nmod tests {"):]
    path.write_text((publish/"oracle/adapter/publication.rs").read_text()+host_publication(stock)+tests)
    shutil.copyfile(publish/"oracle/adapter/diagnostic.rs",cli/"publish_diagnostic.rs")
    path=cli/"sources/preflight.rs"
    site="diagnostics.sort_unstable();\n        diagnostics.dedup();"
    text=path.read_text()
    assert text.count(site)==1
    path.write_text(text.replace(site,"ordered(&mut diagnostics);")+"\n"+(adapter/"order.rs").read_text())
    path=cli/"lib.rs"
    text=path.read_text()
    use_check=text[text.index("    if let Some(u) = file.uses.first()"):text.index("    compile_file(file, None)")]
    for name,body in [("compile","run_text(src, false).0"),("compile_warned","run_text(src, true)")]:
        begin=text.index("{",text.index(f"pub fn {name}(src:"))+1
        end=text.index("\n}",begin)
        text=text[:begin]+"\n    "+body+text[end:]
    start=text.index("pub(crate) fn compile_path_all_warned_in(")
    end=text.index("warned.sort_by_key(warning_rank);",start)
    text=text[:end]+text[end:].replace("warned.sort_by_key(warning_rank);","ordered_warnings(&mut warned);",1)
    text+="\n"+(adapter/"compile.rs").read_text().replace("/* use check */",use_check)
    for lib, target in [("syntax_ffi",tree/"contract/syntax/src/lib.rs"),("cli_k",path)]:
        digest=hashlib.sha256((work/f"lib{lib}.rlib").read_bytes()).hexdigest()
        target.write_text((text if target==path else target.read_text())+"\n// K bindings "+digest+"\n")
    return tree
