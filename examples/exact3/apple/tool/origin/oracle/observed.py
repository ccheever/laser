"""Additional oracle only. The positive integrations use the untouched test files."""
import json, os, re, shutil, subprocess
from pathlib import Path
from integration import put

def function(text,name):
    start=text.index("fn "+name+"(")
    return text[start:text.index("\n}",start)+2]

def journey(tree,root):
    ref=(tree/'apple/tool/tests/account_simulator.rs').read_text()
    source=ref[ref.index('const SIGN_IN'):ref.index('/// The frames an XCTest')]
    laws=re.findall(r'^            (".+"),$',function(ref,'laws'),re.M)
    assert len(laws)==13
    return ('mod offline {\nuse std::collections::BTreeMap;\nuse sha2::{Digest,Sha256};\n'
            'use exact_auth_test_idp::Served;\nconst LAW_NAMES:[&str;13]=['+','.join(laws)+'];\n'
            +source.replace('fn laws(', 'fn original_laws(')
            +function(ref,'sha1')+'\n'+function(ref,'known_keychain_digests')+'\n'
            +(root/'oracle/journey.rs').read_text()+'\n}\n')

def modules(root,tree,product):
    body='''\n#[cfg(test)] mod origin_witnesses {
use super::*;
fn observe(value:serde_json::Value) {
    use std::io::Write;
    let mut f=std::fs::OpenOptions::new().create(true).append(true)
        .open(std::env::var_os("ORIGIN_OBSERVED").unwrap()).unwrap();
    writeln!(f,"{value}").unwrap();
}
'''
    body+=journey(tree,root)
    if (root/'oracle/map_cases.rs').exists():
        body+=(root/'oracle/map_cases.rs').read_text()
        for case in ['a_request_entry_in_an_origin_map_that_asks_no_source_is_refused',
                     'a_write_stamp_entry_in_a_flat_origin_map_is_refused',
                     'clock_setup_entries_are_refused_when_their_facts_are_unused',
                     'an_extra_resource_fails_the_hello_bundle_comparison',
                     'the_projected_entries_are_refused_unless_the_plan_declares_an_order',
                     'a_development_origin_constructor_in_the_live_map_is_refused']:
            body+='\n#[test]\n'+function(product,case)
    if (root/'oracle/unit_cases.rs').exists():
        ref=(tree/'apple/tool/tests/account_origin.rs').read_text()
        lib=(tree/'apple/tool/tests/account_origin/link.rs').read_text()
        body+='\nmod units {use crate::ledger; use super::observe;\n'
        for name in ['archives','live','account_link','no_account_code']:
            body+=function(lib,name).replace('fn account_link(','fn original_account_link(')+'\n'
        body+=(root/'oracle/unit_cases.rs').read_text()+'\n'
        body+=ref[ref.index('fn map('):]+'\n}\n'
    return body+'\n}\n'

def capture(run,root,tree,work,env,refresh=False):
    scratch=work/'observation'
    target=scratch/'overlay'
    if not target.exists(): shutil.copytree(work/'overlay',target,symlinks=True)
    base=tree/'apple/tool/src/build'
    for name in ['account_origin_tests','origin_tests','origin_product','origin_product_tests']:
        file=name+'.rs'
        text=(base/file).read_text()
        if name=='origin_product_tests': text+=modules(root,tree,text)
        put(target/'apple/tool/src/build'/file,text)
    out=scratch/'observations.jsonl'
    out.unlink(missing_ok=True)
    settings=dict(env,ORIGIN_WORK=str(scratch),ORIGIN_OBSERVED=str(out),RUSTC_WRAPPER=str(root/'oracle/driver.py'))
    report=run(['cargo','rustc','--offline','--locked','-p','exact-apple-tool','--lib','--profile','test',
                '--message-format=json','--','--cfg','origin_observe'],tree,settings)
    items=[json.loads(line) for line in report.splitlines() if line.startswith('{')]
    binary=next(m['executable'] for m in items if m.get('executable') and m['target']['name']=='exact_apple_tool')
    log=run([binary,'origin_witnesses::','--test-threads=1'],tree,settings)
    rows=[json.loads(line) for line in out.read_text().splitlines()]
    assert rows and '0 failed;' in log
    dest=root/'oracle/observations.json'
    if refresh: dest.write_text('[\n'+',\n'.join(json.dumps(row) for row in rows)+'\n]\n')
    assert rows==json.loads(dest.read_text())
    return rows

def replay_support(run,root,tree,work,env,native,src,refresh=False):
    from replay import replay
    from collections import Counter
    from verification import proof
    rows=capture(run,root,tree,work,env,refresh)
    helpers=[root/'oracle'/(f+'.lsrk') for f in ('journey','maps','units')]
    body=src.replace('from "types.lsrk" import ', 'from "types.lsrk" import AtSpan, ',1)
    body+='\n'+'\n'.join(re.sub('^from .*$', '',p.read_text(),flags=re.M) for p in helpers if p.exists())
    cases=replay(rows,body)
    (work/'observed.lsrk').write_text(body+cases)
    args=[env['LASER'],'test','observed.lsrk','--json','--native-timeout-ms','3600000']
    report=json.loads(run(args,settings=native))
    assert report['ok'] and report['passed']==len(rows) and len(report['entries'])==1
    assert report['entries'][0]['status']=='complete' and not report['entry_errors']
    (work/'observed_wasm.lsrk').write_text(body+cases.replace('pub fn test_origin_','@export_abi\npub fn test_origin_'))
    lean=run([env['LASER'],'build','observed_wasm.lsrk','--release','--lean','--target=wasm32','-o','observed.wasm'])
    shutil.copyfile(root/'oracle/wasm.js',work/'wasm.js')
    wasm=int(run(['node','wasm.js','observed.wasm',len(rows)]).split()[0])
    assert wasm==len(rows)
    summary=dict(operations=Counter(r[0] for r in rows),passed=report['passed'],wasm=wasm,lean=proof(lean))
    print(summary,flush=True)
    return summary
