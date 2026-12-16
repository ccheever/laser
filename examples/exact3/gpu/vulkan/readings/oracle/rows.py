"""Check shared rows through the joined release ABI against the pinned Rust methods."""
from pathlib import Path
import json
import shutil
import controls
from group import run, rust, S
from judge import integration

def check():
    folder = rust/"gpu/vulkan"
    proc = (folder/"tests/support/processor.rs").read_text()
    pipes = (folder/"src/ffi/pipelines.rs").read_text()
    runner = (folder/"examples/reading/run.rs").read_text()
    def span(s,start,end):
        left=s.index(start)
        return s[left:s.index(end,left)]
    src = "#[derive(Default)]\n"+span(proc,"pub struct Block {","/// A column's cell")
    src += span(proc,"impl Block {","    /// A counter's count")+"}\n"
    src += span(proc,"#[derive(Default)]\nstruct Process {","/// Holds one block")
    src += span(proc,"pub const COUNTERS:","\n")+"\n"
    src += "fn check_counters(block:&Block, process:&Process)->Result<(),String>{\n"
    src += span(proc[proc.index("fn held_to("):],"    for (counter, name)","/// Reads a record")
    src += span(pipes,"#[derive(Clone, Copy, Debug, Default, PartialEq)]\npub(crate) enum Turn","/// A pipeline as the thread")
    src += "struct Compiler { first:AtomicBool }\nimpl Compiler {\n"
    src += span(pipes,"    pub fn turn(&self","\n}")+"\n}\n"
    src += "fn cache_name(process:usize)->String {\n"+span(runner,"let fixture = format!","    let discarded")+"cache}\n"
    def rows(name):
        return list(map(json.loads,Path("oracle/"+name+".jsonl").read_text().splitlines()))
    opens=rows("cache")
    flags=[next(events[0][:3] for k,_,fd,_,events in opens if k==kind and fd) for kind in range(4)]
    src += f"const OPEN:[[u64;3];4]={flags};\n"
    result={}
    for label,name,width in (("LAUNCHES","launch",2),("SETS","sets",7)):
        traces=rows(name)
        result[name]=len(traces)
        src += f"const {label}:&[(u64,u64,u64,&[[u64;{width}]])]=&[\n"
        for a,b,c,events,*_ in traces:
            src += f"({a},{b},{c},&{events}),\n"
        src += "];\n"
    (S/"rows.in").write_text(src)
    oracle=Path("oracle/rows.rs")
    shutil.copyfile(oracle,S/"rows.rs")
    entries=controls.instrument(S/"joined/abi/readings.rs",[oracle],"gv_")
    run(["rustc","--test","--edition=2024","-O",S/"rows.rs",f"-Lnative={S}/joined",
         "-lstatic=readings","-o",S/"rows"],"rows-build")
    log,result["controls"]=controls.compare(S/"rows","rows",entries)
    assert not result["controls"]["unreached"]
    result.update(integration.count(log))
    return result
