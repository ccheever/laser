"""Install only in the scratch workspace. Tests always come from the pin."""
from pathlib import Path
import shutil
import os

here = Path(__file__).parent.resolve()


def package(tree, abi, name, consumer):
    crate = tree/"engine"/consumer
    dep = crate/name
    dep.mkdir(exist_ok=True)
    (dep/"Cargo.toml").write_text(f"""[package]
name = "{name}"
version = "0.1.0"
edition = "2021"
[lib]
path = "lib.rs"
""")
    module = dict(draw_k="drawing",draw_deps="deps")[name]
    from .probe import fault
    src=(abi/(module+".rs")).read_text()
    from owners import extras
    modules=extras() if name=="draw_k" else []
    for extra in modules:
        src+='\npub mod '+extra+' {\n'+(abi/(extra+'.rs')).read_text()+'\n}\n'
    if os.environ.get("CE_PROBE_BINDINGS"): src=fault(src)
    if not (dep/"lib.rs").is_file() or (dep/"lib.rs").read_text()!=src:
        (dep/"lib.rs").write_text(src)
    links="".join(f'    println!("cargo:rustc-link-lib=static={extra}");\n    println!("cargo:rerun-if-changed={{}}/lib{extra}.a",env!("CE_DRAW_ABI"));\n' for extra in modules)
    (dep/"build.rs").write_text(f"""
fn main() {{
    println!("cargo:rerun-if-changed={{}}/lib{module}.a",env!("CE_DRAW_ABI"));
    println!("cargo:rustc-link-search=native={{}}",env!("CE_DRAW_ABI"));
    println!("cargo:rustc-link-lib=static={module}");
{links}}}
""")
    for package in (["core-engine","core-link"] if name=="draw_deps" else [consumer]):
        manifest = tree/"engine"/package/"Cargo.toml"
        spec = f'{name} = {{ path = "../{consumer}/{name}" }}'
        manifest.write_text(manifest.read_text().replace("[dependencies]", "[dependencies]\n"+spec))
        lock = tree/"Cargo.lock"
        text = lock.read_text()
        start = text.index('dependencies = [', text.index(f'name = "exact-{package}"'))+len('dependencies = [')
        lock.write_text(text[:start]+f'\n "{name}",'+text[start:])
    with lock.open("a") as f:
        f.write(f'\n[[package]]\nname = "{name}"\nversion = "0.1.0"\n')


def body(text,name,replacement,indent="    "):
    a=text.index("fn "+name+"(")
    b=text.index("{",a)
    end=text.index("\n"+indent+"}",b)
    return text[:b+1]+"\n"+replacement+text[end:]


def install(rust,work,abi):
    tree=work/"integrated"
    os.environ["CE_DRAW_ABI"]=str(abi)
    os.environ["CE_DRAW_TRANSPORT"]=str(here.parents[1]/"vendor/plan/values/transport.rs")
    os.environ["CE_DRAW_COLUMNS"]=str(here.parents[1]/"vendor/engine/core-plan/bytecode/tables.rs")
    if not tree.exists():
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns(".git","target",".lake"))
    for name in ("Cargo.lock","engine/core-engine/Cargo.toml","engine/core-link/Cargo.toml"):
        shutil.copy2(rust/name,tree/name)
    package(tree,abi,"draw_k","core-engine")
    package(tree,abi,"draw_deps","core-link")
    dst=tree/"engine/core-engine/src"
    orig=rust/"engine/core-engine/src"
    shutil.copyfile(here/"resources.rs",dst/"draw_resources.rs")
    code=(orig/"drawing.rs").read_text()
    code=body(code,"requires_draws",(here/"select.rs").read_text(),"")
    code=code.replace("std::mem::take(&mut self.resources.ready)", "self.resources.drain()")
    a=code.index("        if core.view.scene.session()")
    b=code.index("        #[cfg(exact_app_calls)]",a)
    code=code[:a]+(here/"new.rs").read_text()+code[b:]
    canvas_cfg(rust,tree)
    shutil.copyfile(here/"records.rs",dst/"draw_records.rs")
    code=code.replace("self.draws.counts","self.draws.counts()").replace("self.draws.visits","self.draws.visits()")
    code=code.replace("self.draws.seed_scan = true","self.draws.seed()")
    from . import flight
    (dst/"drawing.rs").write_text(flight.apply(code))
    path=Path("engine/core-link/src/paint_values.rs")
    code=(rust/path).read_text()
    for name in ("animation","press_feedback"):
        code=body(code,name+"_bindings",f"    drawing_bindings(p,{str(name=='animation').lower()}).into_iter()","")
    a=code.index("    if text.is_empty()",code.index("fn parse_keyframe_anim("))
    b=code.index("        return Some(Declaration::EmptyAnim",a)
    code=code[:a]+'''    let active=draw_deps::cl_active(text.as_bytes()).unwrap();
    if std::env::var_os("CE_DRAW_TRACE").is_some(){eprintln!("CE_K {:?}",std::thread::current().name());}
    if !active {
'''+code[b:]
    code=code.replace("press_opacity_active, press_scale_active, ","")
    (tree/path).write_text(code+(here/"motion.rs").read_text())
    return tree


def canvas_cfg(rust,tree):
    build=Path("engine/core-engine/build.rs")
    config=(rust/build).read_text().replace("fn main() {",'fn main() {\n    println!("cargo:rustc-cfg=exact_canvas_field_events");')
    if (tree/build).read_text()!=config: (tree/build).write_text(config)
    original=(rust/"scene/build.rs").read_text()
    scene=tree/"scene/build.rs"
    updated=original.replace('fn main() {','fn main() {\n    println!("cargo:rustc-cfg=exact_apple_canvas");')
    if scene.read_text()!=updated:
        scene.write_text(updated)
    # Select the dependent's Canvas tests without enabling that private
    # cfg on unrelated packages.
    assert not (rust/"apple/build.rs").exists()
    (tree/"apple/build.rs").write_text('fn main(){ if cfg!(feature="canvas-draw"){ println!("cargo:rustc-cfg=exact_apple_canvas"); println!("cargo:rustc-cfg=exact_canvas_field_events"); }}\n')
