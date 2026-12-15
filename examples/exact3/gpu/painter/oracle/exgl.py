import artifacts
from pathlib import Path
import re

def literal(h):
    if h=='-': return 'b""'
    return 'b"'+''.join('\\x'+x for x in re.findall('..',h))+'"'

def cases(s,r,target,run):
    unit=(r/"src/glyph.rs").read_text()
    integration=(r/"tests/glyph_and_blur.rs").read_text()
    src=unit[unit.index("    fn sample_doc()"):unit.index("    fn shelf_eviction_respects")]
    src+=integration[integration.index("fn glyph("):integration.index("#[cfg",integration.index("fn glyph("))]
    src+=integration[integration.index("fn exgl_v1_v2_v3"):integration.index("fn glyph_scene()")]
    (s/"exgl_fixtures.rs").write_text(src.replace("#[test]",""))
    run("rustc","--edition=2024","-O","oracle/exgl.rs","--extern",
        "exact_gpu_painter="+str(target/"release/libexact_gpu_painter.rlib"),"-L",
        "dependency="+str(artifacts.device().parent),"-o",s/"exgl_oracle")
    vectors=run(s/"exgl_oracle")
    Path("oracle/exgl.txt").write_text(vectors)
    tests=generate(vectors)
    return tests

def check(s,r,target,run,test,e,laser):
    tests=cases(s,r,target,run)
    base=Path('vendor/base/006/text.lsrk').read_text()
    glyph=Path("glyph.lsrk").read_text()
    src=base+"\n"+glyph
    k=s/"exgl.lsrk"
    k.write_text(src)
    v=run(laser,"verify",k,"--lean")
    a,n=map(int,re.search(r"(\d+)/(\d+) sites Lean-certified",v).groups())
    run(laser,"build",k,"--lean","--release","--emit-abi",s/"exgl_abi","--static-lib",s/"libexgl.a")
    run("rustc","--edition=2021","-O","--crate-type=rlib","--crate-name=gp_exgl",s/"exgl_abi/exgl.rs",
        "-L",s,"-lstatic=exgl","-o",s/"libgp_exgl.rlib")
    body=src+"\n"+Path("oracle/exgl_replay.lsrk").read_text()
    test(body+"\n".join(tests),"test_exgl")
    seeds=[("truncated exgl header","truncated exgl headers"),("src.len<12","src.len<13"),("version==3","version==2"),
        ("end>text","end>=text"),
        ("base_validate(utf)!=","base_validate(utf)=="),("start>end","start<=end"),
        ("x: doc[1]|","x: 2|"),("n: 2)\n\t\t\t\tfor i","n: 1)\n\t\t\t\tfor i")]
    for j,(old,new) in enumerate(seeds):
        assert old in glyph
        test(body.replace(old,new)+"\n".join(tests),f"exgl_seed{j}",True)
    run(laser,"build",k,"--lean","--release","--target=wasm32","-o",s/"exgl.wasm")
    run("node","oracle/exgl_wasm.js")
    e['exgl']=dict(approved=a,residual=n-a,vectors=len(tests),mutations=len(seeds),wasm=len(tests))

def generate(vectors):
    tests=[]
    for i,line in enumerate(vectors.splitlines()):
        src,n,doc,wire=line.split(' ')
        tests.append(f'''pub fn test_gp_exgl_{i}() -> bool:
	facets no_gc, fuel
	return gp_exgl_case(src: {literal(src)},expected: {n},words: {literal(doc)},wire: {literal(wire)})
''')
    return tests
