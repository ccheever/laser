"""Overlay just the bodies under test in a private build workspace."""
import os, shutil, hashlib
from pathlib import Path

root = Path(os.environ['RUST_TREE']).resolve()
tree = Path(os.environ['CARGO_TARGET_DIR']).resolve()/('transaction-timing' if os.getenv('TX_TIMING') else 'transaction-workspace')
if not (tree/'Cargo.toml').exists():
    shutil.copytree(root,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'),dirs_exist_ok=True)

import re, subprocess, sys
if __package__:
    from . import dispatch
else:
    import dispatch
adapter=Path(__file__).resolve().parent
work=Path(os.environ['TMPDIR']).resolve()
def install():
    (tree/"target").mkdir(exist_ok=True)
    binding=work/'transaction.rs' if os.getenv('TX_TIMING') and not os.getenv('TX_LOCAL_AUDIT') else dispatch.instrument(work)
    subprocess.run(['rustc','--edition=2021','--crate-name=transaction_k','--crate-type=rlib',binding,
                    '-O','-L',work,'-lstatic=transaction','-o',work/'libtransaction_k.rlib'],check=True)
    files={}
    parts=re.split(r'^// (\w+) (\w+)\n',(adapter/'entries.rs').read_text(),flags=re.M)
    for module,name,body in zip(parts[1::3],parts[2::3],parts[3::3]):
        if module not in files:files[module]=(root/'web/src'/(module+'.rs')).read_text()
        s=files[module]
        m=re.search(r'(?m)^( *)(?:pub\(crate\) )?fn '+name+r'\(',s)
        assert m,name
        i=s.index('{',m.end())
        j=i+re.search(r'(?m)\n'+m[1]+r'}$',s[i:]).start()
        files[module]=s[:i+1]+'\n'+body.rstrip()+s[j:]
    files['tx_patch']+='\n'+(adapter/'bridge.rs').read_text()
    files['tx_patch']+='\n// K archive '+hashlib.sha256((work/'libtransaction.a').read_bytes()+binding.read_bytes()).hexdigest()+'\n'
    opt=files['tx_opt'].replace('crate::mutation::request(', 'tx_request(').replace('crate::mutation::resource_gate(', 'tx_gate(')
    a=opt.index('            js.push_str(&format!(',opt.index('if !reach_m.contains'))
    b=opt.index('        } else {',a)
    files['tx_opt']=opt[:a]+"""            js.push_str(&crate::tx_patch::write_tx(128,|dst|transaction_k::web_transaction_mutation_row(
                slot.try_into().unwrap(),0,true,true,&[],b"",b"",dst)).unwrap());
"""+opt[b:]
    files['tx_opt']+='\n'+(adapter/'ops.rs').read_text()
    files['tx_lazy']+='\n'+(adapter/'keep.rs').read_text()
    files['tx_lazy']+='\n'+(adapter/'lazy.rs').read_text()
    files['tx_opt']+="""
fn tx_modes(plan:&Plan)->Vec<u8>{
    plan.mutations.iter().map(|m| u8::from(m.mode!=exact_plan::MutationMode::Newest)).collect()
}
"""
    region=files['region_tx']
    a=region.index('    let mut common_bound:')
    b=region.index('    // 3. Emit one template',a)
    region=region[:a]+(adapter/'session.rs').read_text()+region[b:]
    region=region.replace('common_bound.contains(&dname)',
        'transaction_k::web_transaction_bound(&identifiers,&positions,&set_ends,dname.as_bytes()).unwrap()')
    a=region.index('        let preinstalled_css =')
    b=region.index('        let mut boot_module',a)
    region=region[:a]+(adapter/'emit.rs').read_text()+region[b:]
    region=region.replace('if activation.contains(TX_BOOT_MARK)', 'if transaction_k::web_transaction_record(true,activation.as_bytes()).unwrap()')
    files['region_tx']=region+'\n'+(adapter/'values.rs').read_text()
    cache=files["activation_cache"]
    cache=cache.replace("entries: HashMap<ActivationInput, ActivationOutput>", "entries: TxCacheBridge")
    cache=cache.replace("c.borrow().entries.get(&key).cloned()", "c.borrow_mut().entries.lookup(&key)")
    cache=cache.replace("c.borrow_mut().hits += 1;", "let mut b=c.borrow_mut(); b.hits=b.entries.state[1] as usize;")
    cache=cache.replace("cache.misses += 1;", "").replace("cache.entries.insert(key, output);",
        "cache.entries.publish(&key,output); #[cfg(test)] {cache.misses=cache.entries.state[2] as usize;}")
    cache=cache.replace("by_arms: HashMap<(bool, Option<BTreeMap<u32, usize>>), TxRouteFacts>,",
        "arms:Vec<Option<BTreeMap<u32,usize>>>, facts:Vec<TxRouteFacts>, rows:Vec<u32>, state:[u32;1],")
    a=cache.index("        let key = (tx_split, arms.cloned());")
    b=cache.index("    }\n}",a)
    files["activation_cache"]=cache[:a]+(adapter/"route.rs").read_text()+cache[b:]+"\n"+(adapter/"cache.rs").read_text()
    (work/'forwarding-sites').write_text(str(dispatch.check(files,root)))
    for module,source in files.items():
        p=tree/'web/src'/(module+'.rs')
        if p.read_text()!=source:p.write_text(source)
    temp=tree.parent/'t'
    temp.mkdir(exist_ok=True)
    return dict(os.environ,TMPDIR=str(temp),CARGO_NET_OFFLINE="true",
                NODE_OPTIONS='--require="'+str(adapter/'tempdir.cjs')+'"',TX_LIB=str(work),RUSTC_WRAPPER=str(adapter/'wrapper.py'),
                CARGO_PROFILE_TEST_DEBUG="0",RUST_TEST_THREADS="2",
                RUSTDOCFLAGS=f"-L dependency={work} --extern transaction_k={work}/libtransaction_k.rlib")

def suite(label,opts,env):
    if label=='assigned':
        env=dict(env,TX_RECEIPTS=str(dispatch.destination(work,'r9-assigned')),TX_SKIP_ENTRY='')
    cmd=['cargo','test','--offline','--locked','--no-fail-fast']+opts
    path=work/(label+'.log')
    with path.open('w') as log:
        proc=subprocess.run(cmd,env=env,cwd=tree,stdout=log,stderr=subprocess.STDOUT)
    msg=path.read_text()
    matches=[]
    for part in re.split(r'(?m)(?=^ +(?:Running [^\n]+\.rs \(|Doc-tests ))',msg)[1:]:
        rows=re.findall(r"(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored",part)
        if rows: matches.append(rows[-1])
    result=dict(command=' '.join(cmd),code=proc.returncode,suites=len(matches),
                passed=sum(int(x[0]) for x in matches),failed=sum(int(x[1]) for x in matches),
                ignored=sum(int(x[2]) for x in matches))
    if proc.returncode:
        result['failures']=re.findall(r'^test (\S+) \.\.\. FAILED$',msg,re.M)
        examples=re.findall(r'(?ms)^(?:error\[|thread .*? panicked at ).{0,420}',msg)
        tail='\n'.join(examples[:2]+[msg[-800:]])
        result['output']=tail.replace(str(tree),'$WORKSPACE').replace(str(work),'$TMPDIR').replace(str(tree.parent),'$CARGO_TARGET_DIR').replace(str(Path.home()),'$HOME')
    if label=='assigned' and not proc.returncode:
        dispatch.audit(work,env,msg,result)
    print(label,result,flush=True)
    return result

def checks():
    env=install()
    web=['-p','exact-static-web']
    # Record the two assigned suites separately even if other suites fail.
    for label,opts in [
        ('assigned',web+['--lib','--test','tx_split_adoption','--','tx_','activation_cache','region_tx']),
        ('bake',['-p','exact-web-bake']),
        ('routes',['-p','exact-web-routes-check']),
        ('whole',web)
    ]:
        yield label,suite(label,opts,env)
if __name__=='__main__':
    results=list(checks())
    sys.exit(any(row['code'] for _,row in results))
