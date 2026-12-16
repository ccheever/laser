"""Harvest real core shapes. Private declarations are compiled verbatim."""
import json,os,subprocess as sp
from pathlib import Path
def harvest(work):
    src=Path(os.environ["RUST_TREE"])/"game/core/src"
    inputs=(src/"input.rs").read_text()
    hier=(src/"hier.rs").read_text()
    # Public declarations come from the linked crate. Include private
    # definitions unchanged. Compile the original InputKind and InputEvent
    # again under the two-contact cfg without changing the stock library.
    def derive(text,start,end):
        i=text.index(start)
        return text[text.rindex("#[",0,i) if start.startswith("#[") else text.rindex("#[derive(",0,i):text.index(end,i)]
    links=derive(hier,'#[data(name = "exact.links")]','/// An entity the hierarchy')
    private=derive(inputs,"struct Held {","struct Pending {")
    private+=inputs[inputs.index("struct Pending {"):inputs.index("\n}",inputs.index("struct Pending {"))+2]
    kind=derive(inputs,"pub enum InputKind {","impl InputKind {")
    event=derive(inputs,"pub struct InputEvent {","/// What one player holds")
    matrix=hier[hier.index("#[derive(",hier.index("/// An entity's world pose")):hier.index("/// The breaks of poses")]
    cases="""Identity Entity Links WorldMatrix Ray Pointer Inbound InputEvent Held Axis Press ContactState
        ContactAnchor Pending Message CueKey Cue authoring::Description authoring::Asset authoring::Listed
        authoring::Column authoring::Tool authoring::Member PointerPhase ContactSlot InputKind
        authoring::Sort authoring::Role authoring::Node authoring::Form""".split()
    header='''use exact_game_core::*;
use exact_game_core::data::{Writer,Named};
fn shape<T:Data>(name:&str) {
    let mut w=Writer::new();
    T::shape().encode(&mut w);
    let bytes=w.into_bytes();
    println!("{} {}",name,bytes.iter().map(|b|format!("{b:02x}")).collect::<String>());
}
'''
    out=[]
    for contacts in (False,True):
        types=cases if not contacts else ["InputKind","InputEvent","Pending"]
        body=header+links+matrix+(kind+event if contacts else "")+private+"\nfn main(){\n"
        for ty in types:
            body+=f'shape::<{ty}>(' + ('"Entity"' if ty=="Entity" else f'<{ty} as Named>::NAME') + ');\n'
        code=work/"core_shapes.rs"
        code.write_text(body+"}\n")
        cmd=json.loads((work/"rustc.json").read_text())
        if contacts: cmd+=["--cfg","exact_game_two_contacts"]
        exe=work/"core_shapes"
        sp.run(cmd+["-Copt-level=0","-Cdebug-assertions=yes",code,"-o",exe],check=True)
        for line in sp.check_output([exe],text=True).splitlines():
            out.append(f"{int(contacts)} {line}\n")
    return "".join(out)
if __name__=="__main__": print(harvest(Path(os.environ["TMPDIR"])),end="")

def vectors(text):
    cases=[]
    for line in text.splitlines():
        mode,name,wire=line.split()
        data='b"'+''.join(f'\\x{i:02x}' for i in bytes.fromhex(wire))+'"'
        test=name.replace('.','_')+"_"+mode
        cases.append(f'@export_abi\npub fn test_shared_{test}() -> bool:\n\treturn shared_shape(name: b"{name}", contacts: {str(mode=="1").lower()}, expected: {data})\n')
    return "\n"+"\n".join(cases)
