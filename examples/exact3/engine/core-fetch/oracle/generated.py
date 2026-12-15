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


def driver(libs, work, tree, faults):
    src=Path('oracle/generated.rs').resolve()
    exe=work/('bypass' if faults else 'generated')
    if faults:
        root=work/'bypass-src'
        root.mkdir(exist_ok=True)
        shutil.copyfile(src,root/src.name)
        src=root/src.name
        adapter=root/'adapter'
        shutil.copytree('oracle/adapter',adapter,dirs_exist_ok=True)
        inserted=[]
        for path in adapter.glob('*.rs'):
            code=path.read_text()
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
    subprocess.run(args,cwd=tree,env=dict(os.environ,FETCH_OUT=str(work)),check=True)
    return exe


def compare(libs,work,tree):
    exe=driver(libs,work,tree,False)
    n=1_000_000
    result=subprocess.check_output([exe,str(n)],text=True)
    assert int(result)==n
    print(n,'generated comparisons per entry')
    bad=driver(libs,work,tree,True)
    assert int(subprocess.check_output([bad,'32']))==32
    for name in skips:
        p=subprocess.run([bad,'32'],env=dict(os.environ,SKIP_ENTRY=name),capture_output=True,text=True)
        assert p.returncode==2 and 'DIFFERENCE' in p.stderr,(name,p.stderr)
    print(len(skips),'adapter bypasses rejected')
    return dict(command='oracle/generated.py compare via ./check.sh',seed='0x9e3779b9',per_entry=n,entries=list(skips),bypasses_refused=len(skips))
