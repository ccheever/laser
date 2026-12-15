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
    let mut second=false;
    loop {
        let mut found: Option<&str>=None;
        let mut iter=candidates.clone().into_iter();
        loop {
            let word=iter.next();
            match tree_ffi::cs_suggestion_step(name.as_bytes(),word.unwrap_or_default().as_bytes(),
                found.unwrap_or_default().as_bytes(),second,found.is_some(),word.is_none()).unwrap() {
                0=>{},
                1=>found=word,
                2=>return None,
                3=>{second=true;break;},
                4=>return found,
                _=>unreachable!(),
            }
        }
    }""")
lib=src/"lib.rs"
lib.write_text(lib.read_text()+"\nmod tree_view { use crate::*;\n"+(adapter/"packed.rs").read_text()+"\n}\n")
ctl="ast/controls"
p=src/(ctl+".rs")
p.write_text(p.read_text().split("/// The control an `input`'s literal")[0].rstrip()+"\n" +
             "/// The first unsupported type.\npub fn unsupported_input_type(value:&Expr)->Option<&str>{}\n"+
             "/// True for a text type.\npub fn text_input_type(value:&Expr)->bool{}\n" +
             (adapter/"controls.rs").read_text()+"\nconst CONTROLS:&[&str]=&"+json.dumps(rom("controls","TREE_CONTROLS").split("\0")[:-1])+";\n")
for name in ("is_scroll_document","is_input_multiple","is_input_switch"):
    body(ctl,name,f"let (kind,word)=position(positional); tree_ffi::cs_{name}(tag.as_bytes(),kind,word).unwrap()")
for name in ("input_control","payload_control"):
    body(ctl,name,f"""let (data,fields)=control_args(attrs);
    let i=tree_ffi::cs_{name}(tag.as_bytes(),&data,&fields).unwrap();
    CONTROLS.get(i as usize).copied()""")
body(ctl,"edits_text",'tree_ffi::cs_edits_text(control.unwrap_or("").as_bytes()).unwrap()')
for name,ret in [("unsupported_input_type","v.strings.get(i as usize).copied()"),("text_input_type","assert_ne!(i,u32::MAX); i==1")]:
    body(ctl,name,f"""let mut v=crate::tree_view::View::default();
    let root=v.control(value);
    let i=tree_ffi::cs_{name}(root,&v.rows,&v.cells,&v.ranges,&v.edges,&v.bytes,&mut vec![0;root as usize+1]).unwrap();
    {ret}""")
exec((adapter/"metadata.py").read_text())
exec((adapter/"project.py").read_text())
shutil.copyfile(adapter/"transfer.rs",src/"tree_transfer.rs")
shutil.copyfile("tree_codec.rs",src/"tree_codec.rs")
lib.write_text(lib.read_text()+"\nmod tree_transfer;\n")
replace("parser","file.names = std::mem::take(&mut self.names);","file.names = std::mem::take(&mut self.names);\ncrate::tree_transfer::publish(&mut file);")
