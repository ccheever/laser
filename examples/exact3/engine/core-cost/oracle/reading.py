"""Exercise both overflow settings separately from debug assertions."""
from pathlib import Path
import os,subprocess
w=Path(os.environ['CC_WORK'])
src=Path(os.environ['RUST_TREE'])/'engine/core-cost/src'
def section(path,a,b):
    s=path.read_text()
    i=s.index(a)
    return s[i:s.index(b,i)]
# Use the original kind map before serde_json projection. The normal
# Cargo test exercises both unmodified public APIs including JSON.
judge=src/'judge.rs'
drive=src/'drive.rs'
types=section(judge,'#[derive(Clone, Copy, Debug)]\npub struct Attempt','impl Reading')
kinds=section(drive,'pub fn total','/// A Notes turn').replace('serde_json::Value',"std::collections::BTreeMap<&'static str,u64>").replace('json!(kinds)','kinds')
of=section(judge,'impl Reading','/// Each growth').replace('impl Reading {','').rstrip()[:-1].replace('-> Self','-> Reading').replace('Self {','Reading {').replace('kinds[name].as_u64()','kinds.get(name).copied()').replace('kinds["layout"].is_null()','!kinds.contains_key("layout")')
code='''mod k {include!(concat!(env!("CC_WORK"),"/abi/library.rs"));}
''' +types+'mod reference {use super::{Reading,Attempt}; const BLOCKED:&str="blocked-publication"; const APPLICATION:&str="apply";\n'+kinds+of+'}\nmod drive {use crate::k::*;\n'+section(Path('oracle/adapter/drive.rs.inc'),'pub(crate) fn reading','pub fn by_kind')+'}\n'+section(Path('oracle/adapter/judge.rs.inc'),'impl Reading','pub fn growths')+section(Path('oracle/edges.rs'),'fn audit_phases','fn main()')+Path('oracle/reading.rs').read_text()
(w/'reading.rs').write_text(code)
for overflow,debug in [(True,True),(False,False),(True,False),(False,True)]:
    subprocess.run(['oracle/link.sh','rustc','-Adead_code','--edition=2021','-O','-Coverflow-checks='+str(overflow).lower(),'-Cdebug-assertions='+str(debug).lower(),w/'reading.rs','-L',w,'-lstatic=ccost','-o',w/'reading'],env=dict(os.environ,CARGO_PKG_NAME='exact-core-cost'),check=True)
    subprocess.run([w/'reading'],env=dict(os.environ,CARGO_PKG_NAME='exact-core-cost'),check=True)
