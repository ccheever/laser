"""Test the generated bindings with and without the underlying native call."""
import re
from group_runner import work, run, evidence
from adapter.install import src

# Each entry supplies the Rust answer on the bypass path. Even the two
# writers leave exactly the expected bytes in the caller's loan.
examples = {
    'cli_design_path_in': ('true,u32::MAX,true,false,true,31','31',''),
    'cli_code_beside': ('false,false,0,1','true',''),
    'cli_check_text_data_decls': ('&[1,1,0]','2',''),
    'cli_graph_spec': ('b"./x.json"','1',''),
    'cli_graph_extension': ('b"foo.md"','2',''),
    'cli_graph_data_size': ('3,4','9',''),
    'cli_graph_digest': ('b"abc",&mut buf','64','ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad'),
    'cli_graph_ts_candidate': ('b"app.js",8,&mut buf','6','app.ts'),
    'cli_graph_binding_flags': ('true,false,false,true,true,false,false,true','3',''),
}


def controls():
    files = [src/'sources.rs',*(src/'sources'/f for f in ['load.rs','data.rs','static_data.rs'])]
    installed = '\n'.join(f.read_text() for f in files)
    entries = re.findall(r'cli_k::(\w+)::(cli_\w+)\(',installed)
    assert sorted(n for _, n in entries)==sorted(examples)
    probes = []
    flags = []
    for module in sorted({m for m,_ in entries}):
        abi = (work/'abi'/(module+'.rs')).read_text()
        for m, name in entries:
            if m!=module:
                continue
            args, expected, payload = examples[name]
            a = abi.index('pub fn '+name+'(')
            b = abi.index('let st = unsafe { laser_'+name+'(',a)
            c = abi.index('Ok(out_ret)',b)
            abi = abi[:c]+f'eprintln!("called {name}");\n    '+abi[c:]
            probes.append(f'''{{
                let mut buf=[0u8;64];
                let value=if skip=="{name}" {{
                    buf[..{len(payload)}].copy_from_slice(b"{payload}");
                    {expected}
                }} else {{ {module}::{name}({args}).unwrap() }};
                assert_eq!(value,{expected});
                assert_eq!(&buf[..{len(payload)}],b"{payload}");
            }}''')
        (work/(module+'_receipt.rs')).write_text(abi)
        probes.insert(0,f'#[path="{module}_receipt.rs"] mod {module};')
        flags.extend(['-l','static='+module])
    n=len(flags)//2
    code = probes[:n]+['fn main(){let skip=std::env::args().nth(1).unwrap();']+probes[n:]+['}']
    (work/'controls.rs').write_text('\n'.join(code))
    run(2,'compile_controls',['rustc','--edition=2024','-Awarnings','-O','controls.rs',
                              '-L','native=.',*flags,'-o','controls'])
    required = sorted('called '+name for name in examples)
    assert sorted(run(2,'receipts',['./controls','none']).splitlines())==required
    refused = []
    for name in examples:
        receipts = sorted(run(2,'bypass_'+name,['./controls',name]).splitlines())
        assert receipts!=required and sorted(receipts+['called '+name])==required
        refused.append(name)
    evidence['binding_controls']=dict(entries=len(entries),refused=refused)
