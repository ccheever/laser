"""Require both a native receipt and dependence on its returned value."""
import hashlib
import re
from group_runner import work, run, evidence, oracle
from adapter.install import src

# Actual interop arguments, the pinned result and any initialized prefix.
examples = {
    'cli_design_path_in': ('true,u32::MAX,true,false,true,31','31',''),
    'cli_code_beside': ('false,false,0,1','true',''),
    'cli_check_text_data_decls': ('&[1,1,0]','2',''),
    'cli_graph_spec': ('b"./x.json"','1',''),
    'cli_graph_extension': ('b"foo.md"','2',''),
    'cli_graph_data_size': ('3,4','9',''),
    'cli_graph_digest': ('b"abc",&mut buf','64','ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad'),
    'cli_graph_ts_candidate': ('b"app.js",8,&mut buf','6','app.ts'),
    'cli_graph_bind': ('b"x",b"local/",&[],&[],&[],&[bindings::CliGraphWord{first:0,last:1}],true,false,false,&mut buf[..1],b"import",0,&mut []','0',r'\x01'),
    'cli_graph_table_order': ('b"a.json",&[tables::CliGraphWord{first:0,last:6}],&mut [0u32;1]','1',''),
    'cli_graph_cache_slot': ('b"k",true,&mut ledger::CliGraphIndex::default(),&mut buf,&mut [ledger::CliGraphEntry::default();1]','1','k'),
    'cli_graph_redact': ('b"a/a",b"a",b"k",0,&mut buf','3','k/k'),
    'cli_graph_media': ('b"a",&[],&[],&[media::CliGraphWord{first:0,last:1};2],&mut buf','0',r'\x01\x00'),
}


def sites():
    paths = ['sources.rs',*('sources/'+n+'.rs' for n in ['load','data','static_data','tail'])]
    # The linked archive fingerprint changes between builds. Only the
    # injected comment may vary. Pin the caller as well as the entry
    # list so a dead, duplicated or ignored call invalidates the check.
    return {p:re.sub(r'\n// K archive [0-9a-f]{64}\n\Z','',(src/p).read_text()) for p in paths}


def fingerprints(files):
    return ''.join(hashlib.sha256(s.encode()).hexdigest()+'  '+p+'\n' for p,s in files.items())


def controls():
    files = sites()
    assert fingerprints(files)==(oracle/'adapter/sites.sha256').read_text(), 'adapter call site changed'
    entries = re.findall(r'cli_k::(\w+)::(cli_\w+)\(','\n'.join(files.values()))
    assert sorted(n for _,n in entries)==sorted(examples)
    probes, headers, flags = [], [], []
    for module in sorted({m for m,_ in entries}):
        abi = (work/'abi'/(module+'.rs')).read_text()
        for m,name in entries:
            if m!=module:
                continue
            args,expected,payload = examples[name]
            a = abi.index('pub fn '+name+'(')
            b = abi.index('let st = unsafe { laser_'+name+'(',a)
            c = abi.index('Ok(out_ret)',b)
            # Only the test binding changes. A genuine caller must relay
            # the changed answer even when Rust would still return stock.
            flip = '!out_ret' if expected=='true' else 'out_ret ^ 1'
            abi = abi[:c]+f'''eprintln!("called {name}");
    if std::env::var("PERTURB").as_deref()==Ok("{name}") {{out_ret={flip};}}
    '''+abi[c:]
            probes.append(f'''{{
                let mut buf=[0u8;64];
                let payload=b"{payload}";
                let broken=cfg!(fault="{name}");
                let value=if broken && mode=="skip" {{
                    buf[..payload.len()].copy_from_slice(payload);
                    {expected}
                }} else {{
                    let answer={module}::{name}({args}).unwrap();
                    if broken {{ {expected} }} else {{ answer }}
                }};
                let wanted=if target=="{name}" {{ !({expected}) }} else {{ {expected} }};
                assert_eq!(value,wanted,"{name}");
                assert_eq!(&buf[..payload.len()],payload);
            }}'''.replace('!('+expected+')','('+expected+' ^ 1)' if expected!='true' else 'false'))
        (work/(module+'_receipt.rs')).write_text(abi)
        headers.append(f'#[path="{module}_receipt.rs"] mod {module};')
        flags.extend(['-l','static='+module])
    code = headers+['''fn main(){
        let mode=std::env::args().nth(1).unwrap();
        let target=std::env::var("PERTURB").unwrap();
    ''']+probes+['}']
    (work/'controls.rs').write_text('\n'.join(code))
    args=['rustc','--edition=2024','-Awarnings','controls.rs','-L','native=.',*flags,'-o','controls']
    run(2,'compile_controls',args)
    required=sorted('called '+n for n in examples)
    for name in ['none',*examples]:
        got=run(2,'relay_'+name,['./controls','live'],PERTURB=name)
        assert sorted(got.splitlines())==required
    skipped, replaced = [], []
    for name in examples:
        run(2,'seed_'+name,[*args,'--cfg','fault="'+name+'"'])
        got=run(2,'bypass_'+name,['./controls','skip'],PERTURB='none')
        assert sorted(got.splitlines()+['called '+name])==required
        skipped.append(name)
        got=run(2,'substitute_'+name,['./controls','replace'],exits=(101,),PERTURB=name)
        assert 'called '+name in got and 'assertion `left == right` failed: '+name in got
        replaced.append(name)
    evidence['binding_controls']=dict(entries=len(entries),refused=skipped,substitutions_refused=replaced)
