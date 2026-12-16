"""Generate two independent consumers of the single frozen declaration file."""
from pathlib import Path
import re
import json
from replay_result import complete
import shutil


def declarations():
    groups={}
    for line in Path("types.lsrk").read_text().splitlines():
        if not line.strip() or line.lstrip().startswith("//"):
            continue
        if line.startswith("pub record "):
            name=line.split()[2].rstrip(":")
            assert name not in groups
            groups[name]=[]
        else:
            field,typ=line.strip().split(": ")
            assert re.fullmatch(r"[ui](8|32|64)",typ), line
            groups[name].append((field,typ))
    return groups


def materialize(dest):
    records=declarations()
    shutil.copyfile("types.lsrk",dest/"types.lsrk")
    shared='from "types.lsrk" import '+', '.join(records)+'\n'
    provider=[shared]
    native=['#[allow(non_snake_case,dead_code)] mod relay;','fn main(){ let mut checked=0;']
    caller=[shared,'from "relay.lsrk" import '+', '.join('ses_relay_'+name for name in records)+'\n']
    for i,(name,fields) in enumerate(records.items()):
        provider.append(f'@export_abi\npub fn ses_relay_{name}(row: {name}) -> {name}:\n\treturn row\n')
        args=[]
        conditions=[]
        for j,(field,typ) in enumerate(fields):
            value=i+j+1
            if typ=="u64":
                value+=1<<40
            if typ=="i64":
                value=-value
            args.append(f"{field}: {value}")
            conditions.append(f"result.{field}=={value}")
        native.append(f'let row=relay::{name}{{{", ".join(args)}}};')
        native.append(f'assert_eq!(relay::ses_relay_{name}(row).unwrap(),row); checked+=1;')
        caller.append(f'pub fn test_ses_record_{name}() -> bool:\n'
                      f'\tlet original={name}({", ".join(args)})\n'
                      f'\tlet result=ses_relay_{name}(row: original)\n'
                      f'\treturn {" and ".join(conditions)}\n')
    (dest/"relay.lsrk").write_text("\n".join(provider))
    (dest/"records.lsrk").write_text("\n".join(caller))
    native.append('println!("{}",checked); }')
    (dest/"bindings.rs").write_text("\n".join(native))
    return records


def exercise(run,dest,laser):
    records=materialize(dest)
    stats=complete(json.loads(run(laser,"test","records.lsrk","--json")),"records.lsrk")
    assert stats["passed"]==len(records) and stats["ok"] and not stats["fuel_exhausted"]
    assert set(stats["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    run(laser,"build","records.lsrk","--lean","--release","--target=wasm32","-o","records.wasm")
    wasm=int(run("node","wasm.js","records.wasm"))
    run(laser,"build","relay.lsrk","--release","--lean","--emit-abi",".","--static-lib","librelay.a")
    # The generated interface passes larger records by reference.
    borrowed=re.findall(r"^pub fn (ses_relay_\w+)\(row: &", (dest/"relay.rs").read_text(),re.M)
    caller=dest/"bindings.rs"
    text=caller.read_text()
    for entry in borrowed:
        text=text.replace(entry+"(row)",entry+"(&row)")
    caller.write_text(text)
    run("rustc","--edition=2021","-Awarnings","bindings.rs","-Lnative=.","-lstatic=relay","-o","bindings")
    ffi=int(run("./bindings"))
    assert wasm==ffi==len(records)
    return dict(records=list(records),tested=stats["passed"],arms=stats["arms"],wasm=wasm,rust_abi=ffi,borrowed=len(borrowed))
