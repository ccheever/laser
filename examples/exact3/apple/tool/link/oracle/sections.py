"""Run the literal private Rust decision blocks with borrowed field projections.
The complete crate oracle is separate. These probes require no SDK or catalogue."""
from pathlib import Path
import json,os,re,random,subprocess

def project(rust):
    src=(rust/"src/build/swift_link.rs").read_text()
    selection=(rust/"src/selection.rs").read_text()
    image=selection[selection.index("pub fn image_roots("):].split("\n}",1)[0]+"\n}"
    checks=src[src.index("    let image_roots ="):src.index("    let sites_symbol =")]
    piece=src[src.index("fn select_piece("):src.index("fn link_and_finalize(")]
    defines=src[src.index("        for (needed, flag) in ["):src.index("    if ordinary_resident.is_none() && ctx.has_acceptance")]
    fields=re.findall(r"pub (\w+): bool,",src.split("pub(super) struct SwiftLinkInputs")[1].split("pub(super) fn compile_and_link")[0])
    idx={name:int(n) for name,n in re.findall(r"^const at_link_(\w+)_bit: u32=(\d+)",Path("link.lsrk").read_text(),re.M)}
    assert fields==list(idx)[:len(fields)]
    decl="\n".join(f"{s}:bool," for s in fields)
    init="\n".join(f'{s}: f[{idx[s]}]!=0,' for s in fields)
    code=f'''
use std::path::PathBuf;
mod selection {{ {image} }}
type Result<T>=std::result::Result<T,String>;
fn strings(data:&[&str])->Vec<String>{{ data.iter().map(|s|s.to_string()).collect() }}
struct Own(bool,bool);
impl Own {{ fn is_core(&self)->bool {{self.0}} fn is_dynamic_core(&self)->bool {{self.1}} }}
#[derive(Copy,Clone)]
struct Probe<'a>{{name:&'a str}}
struct SwiftLinkInputs<'a>{{ {decl} app:&'a str,probe:Option<Probe<'a>>,own:Own }}
{piece}
fn verify(ctx:&SwiftLinkInputs,symbols:&str)->Result<()>{{
{checks}
Ok(())
}}
fn flags(ctx:&SwiftLinkInputs,development:bool,reference:bool,sources:&[PathBuf])->String{{
let mut args=Vec::new();{{
{defines}
args.join("\\0")
}}
fn main(){{
    for line in std::io::stdin().lines() {{
        let row=line.unwrap();
        let parts:Vec<_>=row.split('\\t').collect();
        let f=parts[1].as_bytes().iter().map(|b|b-b'0').collect::<Vec<_>>();
        let ctx=SwiftLinkInputs{{ {init}
            app:parts[2], probe:Some(Probe{{name:parts[3]}}),
            own:Own(f[{idx["core"]}]!=0,f[{idx["dynamic"]}]!=0) }};
        let mut sources=Vec::new();
        if f[{idx["transport"]}]!=0 {{sources.push(PathBuf::from("dir/TransportHost.swift"));}}
        match parts[0] {{
            "piece"=>println!("{{}}",select_piece(&ctx)),
            "flags"=>println!("{{}}",flags(&ctx,f[{idx["development"]}]!=0,f[{idx["reference"]}]!=0,&sources)),
            "verify"=>println!("{{}}",verify(&ctx,parts[4]).err().unwrap_or_default()),
            _=>panic!()
        }}
    }}
}}
'''
    return code,idx

def sections(work,run,capture):
    code,idx=project(Path(os.environ["RUST_TREE"])/"apple/tool")
    (work/"sections.rs").write_text(code)
    run("rustc","--edition=2021","-Awarnings","-O","sections.rs","-o","sections")
    roots=json.loads(Path("oracle/roots.json").read_text())
    names="images select_control slider switch_control date_picker video native_views material box_shadow transform scroll_edge refresh motion native_tab_bar custom_fonts keyboard_host image_load".split()
    inputs=[]
    for bit,words in enumerate(roots):
        for w in words:
            inputs.append(["verify",[],f"prefix{w}Suffix"])
        inputs.append(["verify",[names[bit]]," ".join(words)])
        inputs.append(["verify",[]," ".join(reversed(words+words))])
    inputs.extend([["verify",[],"SceneSlider SceneSelect SceneImageView"],["verify",["vectors"],"ImageLoader"],["verify",[],""]])
    choices="image_reports vectors clock core dynamic companion input_catalogue request_catalogue typography native_hints".split()
    rng=random.Random(20261215)
    for _ in range(72):
        inputs.append(["piece",[k for k in choices if rng.randrange(4)==0]])
    inputs.extend([["piece",fields.split()] for fields in ["input_catalogue clock typography","input_catalogue clock typography core","input_catalogue clock typography dynamic","input_catalogue clock typography native_hints","companion clock","vectors clock core","vectors clock","vectors clock image_reports","input_catalogue request_catalogue"]])
    for i in range(16):
        available=list(idx)[:79]+["transport","development","reference"]
        inputs.append(["flags",[n for n in available if i==0 or (i>1 and rng.randrange(2))],
                       ["apple-vectors","apple-tabs","notes","apple-vectors-x"][i%4],["counted","other"][i%2]])
    lines=[]
    for kind,enabled,*args in inputs:
        f="".join("1" if key in enabled else "0" for key in idx)
        app,probe=(args if kind=="flags" else ("",""))
        lines.append("\t".join([kind,f,app,probe,args[0] if kind=="verify" else ""]))
    answers=subprocess.run(["./sections"],cwd=work,input="\n".join(lines)+"\n",capture_output=True,text=True,check=True).stdout.splitlines()
    assert len(inputs)==len(answers)
    path=Path("oracle/sections.json")
    data=json.dumps([row+[answer] for row,answer in zip(inputs,answers)],ensure_ascii=False,indent=1)+"\n"
    if capture: path.write_text(data)
    assert path.read_text()==data
    return len(answers)

def cases():
    from replay import lit,writer
    idx={name:int(n) for name,n in re.findall(r"^const at_link_(\w+)_bit: u32=(\d+)",Path("link.lsrk").read_text(),re.M)}
    names="images select_control slider switch_control date_picker video native_views material box_shadow transform scroll_edge refresh motion native_tab_bar custom_fonts keyboard_host image_load".split()
    for i,(kind,on,*args,want) in enumerate(json.loads(Path("oracle/sections.json").read_text())):
        if kind=="verify":
            flags=sum(1<<names.index(k) for k in on if k in names) | int("vectors" in on)
            body=writer(f"at_link_verify(enabled: {flags}, symbols: {lit(args[0])}",want)
        else:
            data=lit(''.join(chr(int(v in on)) for v in idx))
            if kind=="piece": body=writer("at_link_piece(f: "+data,want)
            else:
                call=f"at_link_defines(f: {data}, app: {lit(args[0])}, probe: {lit(args[1])}, separate: false, ordinary: false, edit b:)"
                prefix=want+("\0" if want else "")
                body=f"""facets fuel
	var b: Arena[u8]=arena_new(0)
	if not {call}: return false
	return b.len>={len(prefix)} and b.as_slice().eq_at(0,{lit(prefix)})"""
        yield f"pub fn test_link_{kind}_section_{i}() -> bool:\n\t{body}\n"
