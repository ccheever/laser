"""Run unchanged Rust readers on seeded synthetic loans, then compare the generated ABI."""
from pathlib import Path
import json, os, shutil


ENTRIES={"ses_why","ses_history_state","ses_history_write","ses_history_shown",
         "ses_history_request","ses_history_message","ses_history_restore",
         "ses_history_layout","display_f64","record_traces","query_traces","layout_traces","reply_traces","between_traces"}


def verify(observed,count):
    assert set(observed["counts"])==ENTRIES
    assert all(n==count for n in observed["counts"].values())
    assert 0<observed["invalid_utf8"]<count and 0<observed["nan_class"]<count


def references(ws):
    src=(ws/"session/src/record.rs").read_text()
    def region(a,b):
        start=src.index(a)
        return src[start:src.index(b,start)]
    # Private reader methods borrow only the engine response or input data
    # below. Keep the exact pin's parser and request walk, including errors.
    return '''
use super::*;
''' + region("const ANSWERS:", "impl<E:") + '''
pub fn subject(subject:&str,name:&str)->(u32,u32,u32,u64,u64) {
''' + region('        let ticket_ref =','        let qualified =') + region('        let node = subject','        let path =') + '''
    let start=session.map_or(0,|s| s.len() as u32+1);
    let foreign=u32::from(session.is_some_and(|s|s!=name) && requested.is_some());
    match (requested,node) {
        (Some((t,Some(g))),_) => (2,start,foreign,t,g),
        (Some((t,None)),_) => (1,start,foreign,t,0),
        (None,Some(id)) => (3,start,0,id.into(),0),
        _ => (0,start,0,0,0),
    }
}
impl State<Frame> {
    pub fn slot(&self,all:&[Recorded],path:&str)->Result<Why,String> { self.state(all,path) }
''' + src[src.index("    fn state(&self, all:"):] + '''
pub fn ask(all:&[Recorded],t:u64)->Result<Why,String>{request(all,t,|_|None)}
'''


def fixtures(ws):
    # Use the same actual receiver code as the shipping projection. The
    # engine is controlled so journal length can differ from turn count.
    ref=(ws/"session/src/record.rs").read_text()
    adapter=Path("oracle/adapter/record.rs").read_text()
    rec=Path("oracle/generated_record.rs").read_text()
    replies=Path("oracle/generated_replies.rs").read_text()
    impl="\nimpl State {\n"
    yield "record_stock",rec+"\nuse super::between::Between;"+impl+ref[ref.index("    pub(super) fn record("):ref.index("    fn recorded(")]+"}\n"
    yield "record_linked",rec+"\nuse super::{k,linked_between::Between};\n"+adapter[adapter.index("// RECORD LOANS"):adapter.index("impl<E:")]+impl+adapter[adapter.index("    fn between_rows("):adapter.index("    fn recorded(")]+"}\n"
    yield "linked_queries",("""
use super::*;
use super::text as message;
pub struct Reader { pub engine:Frame }
impl Reader {
    fn declared_target(&self,_:&str)->Option<String>{None}
""" + adapter[adapter.index("    fn state("):adapter.index("pub(super) fn shown_node")]
          .replace("    fn state(","    pub fn state(").replace("    fn request(","    pub fn request(")
        +adapter[adapter.index("fn commit_tag("):]
        +adapter[adapter.index("fn label_text("):adapter.index("impl<E:")])
    yield "replies_stock",replies+'\n#[path="../src/state/replies.rs"] mod reference;\n'
    yield "replies_linked",replies+"""
mod record { pub(super) use crate::text as message; }
mod linked {
"""+Path("oracle/adapter/replies.rs").read_text().replace("use ses_bindings as k;","")+"\n}\n"


def fault_abi(dest,work):
    # Flip a successful K return after the call, keeping its hit intact.
    abi=(dest/"session.rs").read_text()
    for name,change in [("ses_history_report","out_ret=!out_ret;"),("ses_record","out_ret=0;")]:
        offset=abi.index("    Ok(out_ret)",abi.index("pub fn "+name+"("))
        abi=abi[:offset]+"""
    static CORRUPT: std::sync::OnceLock<bool>=std::sync::OnceLock::new();
    if *CORRUPT.get_or_init(|| std::env::var("HISTORY_CORRUPT").as_deref()==Ok("NAME")) { CHANGE }
""".replace("NAME",name).replace("CHANGE",change)+abi[offset:]
    target=work/"fault_abi.rs"
    target.write_text(abi)
    return target


def compare(work,ws,run,report,count,focus):
    dest=work/"abi"
    data=work/"reference.rs"
    data.write_text(references(ws))
    os.environ.update(HISTORY_ABI=str(fault_abi(dest,work)),HISTORY_REF=str(data))
    path=ws/"session/examples/history_generated.rs"
    path.parent.mkdir(exist_ok=True)
    extras=[]
    for stem,source in fixtures(ws):
        extra=path.with_name(stem+".rs")
        extra.write_text(source)
        extras.append(extra)
    linked=path.with_name("linked_layout.rs")
    linked.write_text(Path("oracle/adapter/layout.rs").read_text()
                      .replace("use ses_bindings as k;","use super::k;")
                      .replace("fn layout(","fn linked_layout("))
    between=path.with_name("linked_between.rs")
    between.write_text((ws/"session/src/state/between.rs").read_text().split("impl Between {")[0]
                       +Path("oracle/adapter/between.rs").read_text().replace("use ses_bindings as k;","use super::k;"))
    shutil.copyfile("oracle/generated.rs",path)
    try:
        run("cargo","rustc","--offline","--locked","-p","exact-session","--example","history_generated",
            "--","-Copt-level=3","-L",dest,"-lstatic=session",cwd=ws,log="generated-build.log")
        # Cargo cannot see changes in the native archive via -l alone.
        # A new example source mtime above forces the final link.
        r=run(work.parent/"debug/examples/history_generated",str(count),focus,cwd=ws,log="generated.log")
        observed=json.loads(r.stdout)
        for key,n in observed["counts"].items():
            assert n==count,key
        assert observed["counts"]
        if focus=="all": verify(observed,count)
        wrong={}
        for group,key,marker in [("replies","ses_history_report","reply trace"),("record","ses_record","record trace")]:
            if focus not in (group,"all"): continue
            os.environ["HISTORY_CORRUPT"]=key
            try:
                z=run(work.parent/"debug/examples/history_generated","4096",group,cwd=ws,allow=True,log=group+"-wrong.log")
                assert z.returncode and marker in z.stdout,(key,"adapter ignored changed K result",z.stdout[-450:])
                wrong[key]=next(line.strip() for line in z.stdout.splitlines() if marker in line)[:140]
            finally:
                os.environ.pop("HISTORY_CORRUPT")
        observed["wrong_answers"]=wrong
        report["generated"]=observed
        print("Generated",observed,flush=True)
    finally:
        path.unlink()
        for extra in extras: extra.unlink()
        linked.unlink()
        between.unlink()
