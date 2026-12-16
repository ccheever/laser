"""Build the differential driver with unmodified Rust and the adapter."""
import os
from pathlib import Path
import re
import shutil
import subprocess

# The second build has a separate early-return switch for every public
# callback/decoder. The ordinary comparison uses the unedited adapter.
skips = {
    'reply':'None',
    'listed':'None',
    'decode':'(None, Counts::default())',
    'decode_bound':'(None, Counts::default())',
    'decode_bound_flat':'(None, None, Counts::default())',
    'decode_bound_mapped':'(None, Counts::default())',
    'decode_bound_paged':'(Err(PageFailure::InvalidRequestUrl), Counts::default())',
    'decode_bound_paged_spelled':'(Err(PageFailure::InvalidRequestUrl), Counts::default())',
    'normalized_request_url':'None',
    'failure':'Failure::unspecified()',
    'request':'Err(Failure::unspecified())',
    'page':'Err(Failure::unspecified())',
}


# Trace only the additional fault-injection build. Log a call after the
# generated wrapper has accepted the status returned by the K library.
def trace_bindings(work, root):
    for rel in ('abi/fetch.rs','diag/diagnose.rs'):
        src=(work/rel).read_text()
        dst=root/rel
        dst.parent.mkdir(exist_ok=True)
        def record(match):
            # While the driver checks the entry named by CORRUPT_ENTRY, flip
            # every output word and byte K wrote and negate a boolean result.
            # An adapter that does not use K's answer cannot see the change.
            params,ret=re.match(r'pub fn fetch_\w+\((.*)\) -> Result<(\w+), LaserError>',match[0]).groups()
            outs=re.findall(r'(\w+): &mut \[(?:u8|u32|u64)\]',params)
            flips=''.join(f' for x in {o}.iter_mut() {{ *x ^= 1; }}' for o in outs)
            if ret=='bool': flips+=' out_ret = !out_ret;'
            return match[0]+'\n    eprintln!("returned '+match[1]+'");\n    if crate::corrupting() {'+flips+' }'
        code=re.sub(r'(?ms)^pub fn (fetch_\w+)\([^\n]*\n[^}]*?let st = unsafe .*?LaserError::from_status\(st\)\?;',record,src)
        assert code!=src,rel
        dst.write_text(code)


def traced_calls(exe, count):
    expected={
        'decode':'select', 'reply':'select', 'bound':'select', 'flat':'select',
        'mapped':'select paths', 'listed':'select listing_request',
        'page':'select page', 'failure':'failure', 'paged':'select continuation',
        'spelled':'select continuation', 'normalize':'normalize', 'request':'request variables',
    }
    result=subprocess.run([exe,str(count)],capture_output=True,check=True,text=True)
    assert int(result.stdout)==count
    calls={name:set() for name in expected}
    seen=dict.fromkeys(expected,0)
    current=set()
    for line in result.stderr.splitlines():
        if line.startswith('returned fetch_'):
            current.add(line.split('fetch_',1)[1])
        if line.startswith('checked '):
            name=line.split()[1]
            assert set(expected[name].split())<=current,(name,current)
            calls[name].update(current)
            seen[name]+=1
            current.clear()
    assert all(n==count for n in seen.values()),seen
    assert {'link','cursor','landing','plan','graphql','hook'}<=set.union(*calls.values()),calls
    return {name:sorted(items) for name,items in calls.items()}


def driver(libs, work, tree, faults, program="generated"):
    src=Path('oracle/'+program+'.rs').resolve()
    exe=work/('bypass' if faults else program)
    if faults:
        root=work/'bypass-src'
        root.mkdir(exist_ok=True)
        trace_bindings(work,root)
        shutil.copyfile(src,root/src.name)
        src=root/src.name
        adapter=root/'adapter'
        shutil.copytree('oracle/adapter',adapter,dirs_exist_ok=True)
        inserted=[]
        for path in adapter.glob('*.rs'):
            code=path.read_text().replace('env!("FETCH_OUT")','env!("FETCH_TRACE")')
            for name,value in skips.items():
                m=re.search(r'\bfn '+name+r'\b[^{]*\{',code)
                if m:
                    inserted.append(name)
                    fault='if std::env::var("SKIP_ENTRY").as_deref()==Ok("'+name+'"){return '+value+';}'
                    code=code[:m.end()]+fault+code[m.end():]
            path.write_text(code)
        assert sorted(inserted)==sorted(skips)
    args=['rustc','--edition=2021','-O','-Cpanic=abort',src,'-o',exe,'-L',work,'-lstatic=fetch','-lstatic=diagnose']
    for name in ('exact_core_fetch','exact_core_data','exact_plan'):
        lib,=[x for x in libs.values() if re.fullmatch('lib'+name+'(-[a-f0-9]+)?[.]rlib',Path(x).name)]
        args.extend(['--extern',name+'='+lib])
    args.extend('-Ldependency='+p for p in sorted({str(Path(x).parent) for x in libs.values()}))
    env=dict(os.environ,FETCH_OUT=str(work))
    if faults:
        env['FETCH_TRACE']=str(root)
        args.extend(['--cfg','fetch_trace'])
    subprocess.run(args,cwd=tree,env=env,check=True)
    return exe


def compare(libs,work,tree):
    exe=driver(libs,work,tree,False)
    n=1_000_000
    result=subprocess.check_output([exe,str(n)],text=True)
    assert int(result)==n
    print(n,'generated comparisons per entry')
    bad=driver(libs,work,tree,True)
    calls=traced_calls(bad,32)
    print(len(calls),'entries returned from K at runtime')
    for name in skips:
        p=subprocess.run([bad,'32'],env=dict(os.environ,SKIP_ENTRY=name),capture_output=True,text=True)
        assert p.returncode==2 and 'DIFFERENCE' in p.stderr,(name,p.stderr)
    print(len(skips),'adapter bypasses rejected')
    # K's answer is used: corrupting what K returned while one entry is
    # checked must change that entry's answer or stop the driver.
    used={}
    for name in calls:
        p=subprocess.run([bad,'32'],env=dict(os.environ,CORRUPT_ENTRY=name),capture_output=True,text=True,timeout=900)
        assert p.returncode!=0,(name,'K output corrupted and the answer did not change')
        lines=[x for x in p.stderr.splitlines() if x.startswith('DIFFERENCE')]
        if lines: assert lines[0].split()[1]==name,(name,lines[0][:200])
        used[name]='difference' if lines else 'stopped'
    print(len(used),'entries changed when their K output was corrupted')
    return dict(command='oracle/generated.py compare via ./check.sh',seed='0x9e3779b9',per_entry=n,entries=list(skips),bypasses_refused=len(skips),returned_from_k=calls,corrupted_k_output=used)


def audited(libs,work,tree):
    """Replay the audit inputs, then a million grammar inputs per entry."""
    exe=driver(libs,work,tree,False,'regressions')
    p=subprocess.run([exe],capture_output=True,text=True)
    if p.returncode:
        print(p.stdout,p.stderr[-4000:])
        p.check_returncode()
    replayed=int(p.stdout)
    print(replayed,'audit inputs matched Rust')
    exe=driver(libs,work,tree,False,'grammar')
    n=1_000_000
    p=subprocess.run([exe,str(n)],capture_output=True,text=True)
    if p.returncode:
        print(p.stdout,p.stderr[-4000:])
        p.check_returncode()
    assert int(p.stdout)==n
    classes={}
    for line in p.stderr.splitlines():
        count,name=line.split(None,1)
        classes[name]=int(count)
    entries=sorted({k.split()[0] for k in classes})
    assert entries==['graphql','link','normalize','request'],entries
    for entry in entries:
        assert sum(v for k,v in classes.items() if k.split()[0]==entry)==n,entry
    print(n,'grammar inputs per entry matched Rust for',', '.join(entries))
    return dict(command='oracle/generated.py audited via ./check.sh',regressions=replayed,
        grammar=dict(seed='0x2545f4914f6cdd1d',per_entry=n,entries=entries,outcomes=classes))
