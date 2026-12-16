"""Replay both pinned Cargo log formats and partial records."""
import json
import os
from pathlib import Path
import re
import subprocess
from recipe_tests import literal

vectors=Path(__file__).resolve().parent/"configuration_vectors.jsonl"


def inputs(build):
    tests=(build/"device_inputs_tests.rs").read_text()
    case=tests[tests.index("fn cargo_configuration_records_name_discovered_files()"):]
    case=case[:case.index("\n}")]
    logs=re.findall(r'let (?:log|cargo_1_100) = concat!\((.*?)\n    \);',case,re.S)
    assert len(logs)==2
    log,modern=["".join(json.loads(line.strip()[:-1]) for line in block.splitlines() if line.strip()) for block in logs]
    yield from (log,modern,log.splitlines()[0])
    marker='load config from file path="'
    cli=marker+'cli" why_load=Cli'
    for row in ["","x","why_load=Cli",marker,marker+"not closed",marker[:-1],
                marker+'x"',marker+'" why_load=Cli',cli,cli+"\r",cli+"\r\n",
                marker+'w"why_load=Cli',marker+'x""why_load=Cli',marker+'why_load=Cli"',
                marker+'a\\" why_load=Cli',marker+'a"why_load=Cli!',marker+'x" WHY_LOAD=Cli',
                "z"+marker+"embedded"+marker+'z" why_load=Cli',marker+'🍒/c" x\0z']:
        yield row
        yield row+"\n"+cli
        yield cli+"\r\n"+row
    for sep in [" ","\t","\r","\u00a0","\u2000","\u2029","\u3000","\u200b","\0"]:
        yield marker+'user" \n'+marker+'cli"why_load=File'+sep+'why_load=Cli'+sep+'other'
    yield (marker+'f"\r\n')*12+cli
    yield cli+"\n"+"prefix"+marker+"x"*152+"\r\n"
    yield cli+"\n"+marker+'first"\n'+marker+'last"'


def harvest(work):
    build=Path(os.environ["RUST_TREE"])/"apple/tool/src/build"
    rust=(build/"catalogue.rs").read_text()
    start=rust.index("pub(super) fn cargo_configuration(")
    code=rust[start:rust.index("\n}",start)+2]
    source="""use std::{io::Read,path::PathBuf};
type Result<T> = std::result::Result<T,Box<dyn std::error::Error>>;
mod catalogue {
use super::*;
"""+code+r'''
}
fn main(){
    let mut log=String::new();
    std::io::stdin().read_to_string(&mut log).unwrap();
    let emit=|v:&[u8]|{for b in v {print!("{b:02x}");}println!();};
    match catalogue::cargo_configuration(&log) {
        Ok(paths)=>{println!("+");for p in paths {emit(p.as_os_str().as_encoded_bytes());}},
        Err(e)=>{println!("-");emit(e.to_string().as_bytes());}
    }
}
'''
    (work/"configuration_reference.rs").write_text(source)
    subprocess.run(["rustc","--edition=2021","configuration_reference.rs","-o","configuration_reference"],cwd=work,check=True)
    rows=[]
    for log in inputs(build):
        answer=subprocess.check_output([work/"configuration_reference"],input=log.encode(),cwd=work).decode().splitlines()
        rows.append(json.dumps([log,answer]))
    return "".join(line+"\n" for line in rows)


def cases():
    for i,line in enumerate(vectors.read_text().splitlines()):
        log,(tag,*values)=json.loads(line)
        size=len(values)*2 if tag=="+" else 32
        n=len(bytes.fromhex(values[0])) if tag=="-" else 0
        code=[f"pub fn test_at_config_{i}() -> bool:", "\tfacets fuel",
              "\tlet log="+literal(log.encode()),
              f"\tvar ranges: FixedArray[u32,{size+1}]=fixed_new()",
              f"\tvar error: FixedArray[u8,{n+1}]=fixed_new()"]
        def call(a,b):
            return f"at_catalogue_configuration(log:, edit ranges: ranges.as_mut_slice().take_mut({a}), edit error: error.as_mut_slice().take_mut({b}))"
        if tag=="-":
            code += [f"\tfor j in 0..<{n}:", "\t\terror[j]=94",
                     f"\t\tif {call(size,'j')}!= -1 or error[j]!=94: return false",
                     f"\terror[{n}]=94",
                     f"\tif {call(size,n)}!= -{n+1} or error[{n}]!=94: return false",
                     f"\treturn error.as_slice().eq_at(0,{literal(bytes.fromhex(values[0]))})\n"]
        else:
            if size:
                code += [f"\tfor j in 0..<{size}:","\t\tranges[j]=71",f"\t\tif {call('j',0)}!= -1 or ranges[j]!=71: return false"]
            code += [f"\tranges[{size}]=71",f"\tif {call(size,0)}!={size} or ranges[{size}]!=71: return false"]
            for j,h in enumerate(values):
                want=bytes.fromhex(h)
                code += [f"\tif ranges[{j*2+1}]-ranges[{j*2}]!={len(want)}: return false",
                         f"\tif not log.eq_at(ranges[{j*2}],{literal(want)}): return false"]
            code.append("\treturn true\n")
        yield "\n".join(code)
