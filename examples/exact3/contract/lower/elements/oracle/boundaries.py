from parity_report import parity_report
import shutil

def snapshot(lower):
    latest=max(p for p in (lower.parents[1]/'base/snapshot').iterdir() if p.name.isdigit())
    vendor=lower/'vendor/base'
    files=[]
    for p in sorted(vendor.rglob('*.lsrk')):
        rel=p.relative_to(vendor)
        assert p.read_bytes()==(latest/rel).read_bytes(),rel
        files.append(str(rel))
    assert files
    print('base',latest.name,*files,flush=True)
    return dict(snapshot=latest.name,files=files)

def probes(root,work,laser,run):
    shutil.copyfile(root.parent/'shared/occurrences.lsrk',work/'occurrences.lsrk')
    shutil.copyfile(root/'repro/occurrence.lsrk',work/'occurrence.lsrk')
    print(parity_report(run('occurrence',laser,'test','occurrence.lsrk','--json'),'occurrence.lsrk',['test_cl_elements_occurrence']))
    adapter=(root/'oracle/adapter/assembly.py').read_text()
    carry=adapter[adapter.index('assert_ne!(result.overflow'):adapter.index('let info=result.site;')]
    (work/'overflow.rs').write_text((root/'oracle/overflow.rs').read_text().replace('// CARRY',carry))
    results={}
    for checks,debug in [('yes','no'),('no','yes')]:
        run('overflow_build_'+checks,'rustc','--edition=2021','-O','-C','overflow-checks='+checks,
            '-C','debug-assertions='+debug,'overflow.rs','-L','.','-lstatic=elements')
        n,caught=map(int,run('overflow_'+checks,'./overflow').split())
        assert n>0 and (caught>0)==(checks=='yes')
        results[checks]=dict(debug_assertions=debug,cases=n,panics=caught)
    return results
