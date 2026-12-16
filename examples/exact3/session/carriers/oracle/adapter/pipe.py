"""Run carried_tests.rs verbatim with the real engine pipe and small engine value projections."""
from pathlib import Path
import json, shutil, subprocess
from .install import overlay

def run(tree,dest,target,optimize=False):
    # Resolve the exact libraries (and proc macro search paths) from
    # this Cargo build, including toolchains with per-crate out dirs.
    output=subprocess.check_output(["cargo","build","--offline","--locked","-p","exact-session",
        "--target-dir",str(target),"--message-format=json"],cwd=tree,text=True)
    run_with_artifacts(tree,dest,optimize,output)


def run_with_artifacts(tree,dest,optimize,output):
    carrier=tree/"engine/carrier/src"
    source=(tree/"session/src/carried.rs").read_text()
    api=(tree/"engine/api/src/lib.rs").read_text()
    protocol=(carrier/"lib.rs").read_text()
    work=dest/("pipe-opt" if optimize else "pipe")
    work.mkdir(exist_ok=True)
    shutil.copy(carrier/"process.rs",work)
    shutil.copytree(carrier/"process",work/"process",dirs_exist_ok=True)
    shutil.copy(tree/"session/src/carried_tests.rs",work)
    shutil.copy(dest/"channel.rs",work)
    pre='''
use std::sync::{Arc,Mutex,Condvar};
use std::collections::BTreeMap;
use std::process::Command;
use std::time::{Instant,Duration};
use serde::{Serialize,Deserialize};
mod process;
use process::{Carrier,Heard};
type Ticket=u64;
type HostWake=Arc<dyn Fn()+Send+Sync>;
type Starts=Box<dyn Fn()->Command+Send>;
type ModuleAsk=Box<dyn FnMut(Asked)+Send>;
type DurableCompletion=();
#[derive(Clone,Debug,PartialEq,Deserialize)]
struct CapabilityInfo {session:u64,generation:u64,owner:u64,ticket:u64,kind:Kind}
#[derive(Clone,Copy,Debug,PartialEq,Deserialize)]
enum Kind {OneShot,Subscription,Durable(Recovery)}
#[derive(Clone,Copy,Debug,PartialEq,Deserialize)]
enum Recovery {Idempotent,Unknown}
mod ses_bindings {include!("channel.rs");}
'''
    pre+=api[api.index("/// How a request failed before a usable reply"):api.index("/// A durable capability's logical work item")]
    pre+=protocol[protocol.index("pub const MARK"):protocol.index("/// An app's data source")]
    artifacts=[json.loads(line) for line in output.splitlines()]
    # Cargo builds serde twice, once for build scripts and once for the
    # target. Match the target debug profile, retaining proc macro dirs.
    profile,={e["profile"]["debuginfo"] for e in artifacts if e["reason"]=="compiler-artifact"
              and e["target"]["name"]=="exact_session"}
    libs=[(event["target"]["name"],Path(filename),event["profile"]["debuginfo"]) for event in artifacts
          if event["reason"]=="compiler-artifact" for filename in event["filenames"]
          if Path(filename).suffix in (".rlib",".so",".dylib")]
    dirs=sorted({path.parent for _,path,_ in libs})
    args=["rustc","-Awarnings","--edition=2021","--test","pipe.rs","-L",str(dest),"-lstatic=carrier"]
    if optimize:
        # Keep debug-only observers and overflow behavior identical.
        args.extend(["-O","-Cdebug-assertions=yes","-Coverflow-checks=yes"])
    for d in dirs: args.extend(["-L","dependency="+str(d)])
    for dep in ["serde","serde_json"]:
        path,={p for name,p,debug in libs if name==dep and debug==profile and p.suffix==".rlib"}
        args.extend(["--extern",dep+"="+str(path)])
    failures=[]
    for label,s in [("original",source),("linked",overlay(source))]:
        body=s[s.index("/// Development observation"):s.index("    /// Open a hostless")]+"}\n"
        (work/"pipe.rs").write_text(pre+body+'#[path="carried_tests.rs"] mod tests;\n')
        subprocess.run(args+["-o",label],cwd=work,check=True)
        print(label,flush=True)
        if subprocess.run(["./"+label,"--test-threads=1"],cwd=work).returncode:
            failures.append(label)
    if failures: raise RuntimeError(failures)
