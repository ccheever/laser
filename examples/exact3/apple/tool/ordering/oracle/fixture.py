from pathlib import Path
import os,subprocess,re

def selected(path,name):
    # Include only the named helper from a module with unrelated dependencies.
    text=Path(path).read_text()
    return re.search(r"^fn "+name+r"\(.*\n(?:\t.*\n)+",text,re.M)[0]

def sources():
    modules=["base/fields","base/number","base/pull","schema/types","schema/common","schema/numbers","schema/fonts","schema/paint_order","schema/confirmation","schema/bars","stamp/types","stamp/info"]
    parts=[Path(p).read_text() for p in Path("order").read_text().splitlines()]
    for mod in modules:
        s=Path("vendor/"+mod+".lsrk").read_text()
        parts.append(re.sub(r'^from .*$',"",s,flags=re.M))
    for path,name in [("base/json","base_unit"),("schema/node","sc_nth"),("schema/vocabulary","sc_has"),("stamp/plist","ast_put"),("stamp/plist","ast_escape")]:
        parts.append(selected("vendor/"+path+".lsrk",name))
    for name in ("manifest","options","hooks"):
        parts.append(Path("oracle/"+name+".lsrk").read_text())
    return "\n".join(parts)+"\n"

def assemble(work):
    return sources()+"\n".join(Path("oracle/"+p+".lsrk").read_text() for p in ["fixture","fixtures","launch_cases"])

def graphs(tree):
    host=re.search("^host: (.+)$",subprocess.check_output(["rustc","-vV"],text=True),re.M)[1]
    answer=[]
    for i,flags in enumerate(["--cfg exact_core_product","--cfg exact_core_product --cfg exact_typography --cfg exact_canvas_images --cfg exact_scene_colours --cfg exact_native"]):
        graph=subprocess.check_output(["cargo","tree","--offline","--locked","-p","exact-apple-session","-e","normal","--target",host],cwd=tree,env=dict(os.environ,RUSTFLAGS=flags))
        literal=''.join('\\x%02x'%x for x in graph)
        answer.append(f'pub fn test_graph_{i}() -> bool:\n\treturn at_ordering_graph(b"{literal}")\n')
    return "\n".join(answer)
