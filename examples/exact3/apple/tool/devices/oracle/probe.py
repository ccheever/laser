"""Probe only a scratch binding. Capture one stock-matching native result
per entry, including caller-owned state, then substitute it either before or after calling K.
"""
from collections import Counter
import re
from pathlib import Path


def bindings(work):
    def wrap(m):
        header,name,body=m.groups()
        result=re.search(r"Result<(\w+), LaserError>",header)[1]
        edits=re.findall(r"(\w+): &mut \[(\w+)\]",header)
        types="".join(f"Vec<{ty}>," for _,ty in edits)
        fields="".join(f"&*{arg}," for arg,_ in edits)
        restore="\n".join(f"        {arg}.copy_from_slice(&saved.{i});"
                          for i,(arg,_) in enumerate(edits,1))
        bypass=f'''
    static FIRST: std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(true);
    let first_probe=FIRST.swap(false,std::sync::atomic::Ordering::Relaxed);
    eprintln!("request {name}");
    let tape=std::path::PathBuf::from(std::env::var_os("DEVICE_TAPE").unwrap()).join("{name}");
    if first_probe && std::env::var("DEVICE_SKIP").as_deref()==Ok("{name}") {{
        let saved: ({result},{types})=serde_json::from_slice(&std::fs::read(&tape).unwrap()).unwrap();
{restore}
        return Ok(saved.0);
    }}'''
        assert "laser_"+name+"(" in body and "LaserError::from_status(st)?;" in body
        record=f'''LaserError::from_status(st)?;
    eprintln!("completed {name}");
    if first_probe && std::env::var("DEVICE_REPLACE").as_deref()==Ok("{name}") {{
        let saved: ({result},{types})=serde_json::from_slice(&std::fs::read(&tape).unwrap()).unwrap();
{restore}
        return Ok(saved.0);
    }}
    eprintln!("witness {name}");
    if first_probe && std::env::var_os("DEVICE_SKIP").is_none() {{
        std::fs::write(tape,serde_json::to_vec(&(out_ret,{fields})).unwrap()).unwrap();
    }}'''
        return header+bypass+body.replace("LaserError::from_status(st)?;",record)
    raw=(work/"abi/devices.rs").read_text()
    new=re.sub(r'(?ms)^(pub fn (at_\w+)\([^\n]*\{)(.*?^\})',wrap,raw)
    assert new.count("witness at_")==raw.count("pub fn at_")
    path=work/"probed.rs"
    path.write_text(new)
    return str(path)


def calls(result,kind="witness"):
    return Counter(re.findall(r"^"+kind+r" (at_\w+)$",result.stderr,re.M))


def missing(result):
    return calls(result,"request")-calls(result)


def entries(tree):
    return set(re.findall(r"device_ffi::(at_\w+)", "".join((tree/"apple/tool/src"/f).read_text()
            for f in ["simulator.rs","interactive.rs"])))
