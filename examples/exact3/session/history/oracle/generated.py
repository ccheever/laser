"""Run unchanged Rust readers on seeded synthetic loans, then compare the generated ABI."""
from pathlib import Path
import json, os, shutil


ENTRIES={"ses_why","ses_history_state","ses_history_write","ses_history_shown",
         "ses_history_request","ses_history_message","ses_history_restore",
         "ses_history_layout","display_f64","layout_traces","reply_traces","between_traces"}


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


def compare(work,ws,run,report,count,focus):
    dest=work/"abi"
    data=work/"reference.rs"
    data.write_text(references(ws))
    os.environ.update(HISTORY_ABI=str(dest/"session.rs"),HISTORY_REF=str(data))
    path=ws/"session/examples/history_generated.rs"
    path.parent.mkdir(exist_ok=True)
    extra=path.with_name("generated_replies.rs")
    shutil.copyfile("oracle/generated_replies.rs",extra)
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
        report["generated"]=observed
        print("Generated",observed,flush=True)
    finally:
        path.unlink()
        extra.unlink()
        linked.unlink()
        between.unlink()
