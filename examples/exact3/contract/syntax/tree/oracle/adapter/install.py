"""Replace method bodies in the scratch copy only. Keep the Rust public types."""
import ast, json, os, re, shutil
from pathlib import Path
adapter = Path(__file__).resolve().parent
group = adapter.parents[1]
src = Path("work/contract/syntax/src")
assert Path.cwd().is_relative_to(Path(os.environ["TMPDIR"]).resolve())
shutil.copytree(Path(os.environ["RUST_TREE"])/"contract/syntax/src", src, dirs_exist_ok=True)
def replace(file,old,new):
    p=src/(file+".rs")
    code=p.read_text()
    assert code.count(old)==1,old
    p.write_text(code.replace(old,new))
def body(file,method,code,after="",occurrence=0):
    p=src/(file+".rs")
    text=p.read_text()
    off=text.index(after)
    for i in range(occurrence+1):
        off=text.index("fn "+method,off)+3
    a=text.index("{",off)
    b=a+1
    level=1
    while level:
        level+=(text[b]=='{')-(text[b]=='}')
        b+=1
    p.write_text(text[:a+1]+"\n"+code+"\n"+text[b-1:])
def rom(file,name):
    k=(group/(file+".lsrk")).read_text()
    return ast.literal_eval(re.search("^const CS_"+name+": Slice\\[u8\\]=(.*)$",k,re.M)[1]).decode()
def constant(file,kfile,name,value=None):
    p=src/(file+".rs")
    a=p.read_text().index("pub const "+name+":")
    b=p.read_text().index("=",a)+1
    end=p.read_text().index(";",b)
    p.write_text(p.read_text()[:b]+json.dumps(rom(kfile,name) if value is None else value,ensure_ascii=False)+p.read_text()[end:])
constant("state","state","STATES",rom("state","STATES").split("\0")[:-1])
constant("part","state","PLACEHOLDER_COLOR")
for name in ["part","state"]:
    body(name,name+"_attr",f"""
    let mut dst=vec![0; {name}.len()+property.len()+1];
    let n=tree_ffi::cs_{name}_attr({name}.as_bytes(), property.as_bytes(), &mut dst).unwrap();
    assert_eq!(n as usize,dst.len());
    String::from_utf8(dst).unwrap()""")
body("state","state_of","""
    let i=tree_ffi::cs_state_of(attr.as_bytes()).unwrap();
    (i!=u32::MAX).then(||(&attr[1..i as usize], &attr[i as usize+1..]))""")
body("ast/spelling","one_spelling_edit","tree_ffi::cs_one_spelling_edit(a,b).unwrap()")
body("ast/spelling","suggestion","""
    let words: Vec<_>=candidates.into_iter().collect();
    let mut text=Vec::new();
    let ends=words.iter().map(|s|{
        text.extend_from_slice(s.as_bytes());
        u32::try_from(text.len()).unwrap()
    }).collect::<Vec<_>>();
    let i=tree_ffi::cs_suggestion(name.as_bytes(),&text,&ends).unwrap();
    words.get(i as usize).copied()""")
