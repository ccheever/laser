"""Inject fault switches in a private copy of laser's generated Rust ABI.
Witnesses are emitted only after the native call has returned successfully.
"""
import re
from pathlib import Path

def bindings(work):
    def wrap(m):
        header,name,body=m.groups()
        # In the pure scenario returning 321 preserves the exact stock answer.
        result="Ok(321)" if name=="at_parse_launch_pid" else "Err(LaserError::Fail(91))"
        bypass=f'''
    if std::env::var("DEVICE_SKIP").as_deref()==Ok("{name}") {{
        eprintln!("bypass {name}");
        return {result};
    }}'''
        assert "laser_"+name+"(" in body and "LaserError::from_status(st)?;" in body
        return header+bypass+body.replace("LaserError::from_status(st)?;",
            'LaserError::from_status(st)?;\n    eprintln!("witness '+name+'");')
    raw=(work/"abi/devices.rs").read_text()
    new=re.sub(r'(?ms)^(pub fn (at_\w+)\([^\n]*\{)(.*?^\})',wrap,raw)
    assert new.count("witness at_")==raw.count("pub fn at_")
    path=work/"probed.rs"
    path.write_text(new)
    return str(path)

def calls(result):
    return set(re.findall(r"^witness (at_\w+)$",result.stderr,re.M))

def entries(tree):
    return set(re.findall(r"device_ffi::(at_\w+)", "".join((tree/"apple/tool/src"/f).read_text()
            for f in ["simulator.rs","interactive.rs"])))
