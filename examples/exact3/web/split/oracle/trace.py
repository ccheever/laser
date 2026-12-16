"""Exercise the two pure regions admission cases using the owner's adapter."""
import os,re,subprocess,skip,substitute
from pathlib import Path
from prepare import work,regions
from integrate import suite

def trace():
    provider=Path('../regions')
    source=(provider/'eligibility.lsrk').read_text()
    stop=source.index('// Each instruction',source.index('pub fn web_regions_read('))
    module=work/'traced.lsrk'
    module.write_text((work/'websplit.lsrk').read_text()+'\n'+source[:stop]+'\n')
    flags=['--static-lib',work/'libtraced.a','--emit-abi',work]
    subprocess.run([os.environ['LASER'],'build',module,'--release','--lean',*flags],check=True)
    bindings=(work/'traced.rs').read_text()
    # Count only completed safe calls. No test or expected output changes.
    def record(m):
        return m[1]+'''    eprintln!("SPLIT-CALL {} '''+m[2]+'''",std::thread::current().name().unwrap_or(""));
    if std::env::var("SPLIT_POISON").as_deref()==Ok("'''+m[2]+'''") {
        eprintln!("SPLIT-POISON '''+m[2]+'''");
        return Ok(Default::default());
    }
    Ok(out_ret)'''
    code=re.sub(r'(pub fn (web_\w+)\([^\n]*\{\n(?:(?!^\}).)*?LaserError::from_status\(st\)\?;\n)    Ok\(out_ret\)',record,bindings,flags=re.S|re.M)
    assert code.count('SPLIT-CALL')==len(re.findall(r'^pub fn web_',bindings,re.M))
    code=skip.instrument(code)
    assert 'SPLIT-EARLY' in code
    (work/'trace_calls.rs').write_text(code)
    subprocess.run(['rustc','--edition=2021','--crate-name=split_k','--crate-type=rlib',work/'trace_calls.rs',
                    '-O','-L',work,'-lstatic=traced','-o',work/'libsplit_k.rlib'],check=True)
    # Only in the staged Rust copy. The dependency's production and
    # adapter sources are read from the same integration commit.
    bridge=(provider/'oracle/adapter/bridge.rs').read_text()
    helper=bridge[bridge.index('fn router_id('):bridge.index('fn region_flags(')]
    entries=(provider/'oracle/adapter/entries.rs').read_text()
    body=entries.split('// regions/eligibility.rs data_eligible\n')[1].split('// regions/eligibility.rs route_addressed')[0]
    ref=regions/'eligibility.rs'
    original=ref.read_text()
    data=regions/'data_split.rs'
    saved=data.read_text()
    i=original.index('{',original.index('fn data_eligible('))+1
    j=original.index('\n}',i)
    staged={}
    try:
        ref.write_text(original[:i]+'\n'+body.replace('regions_k::','split_k::')+original[j:]+'\n'+helper)
        data.write_text(saved+skip.runtime_case())
        staged,owners=substitute.install()
        result=suite('traced',['-p','exact-static-web','--lib','regions::data_split::tests::','--','--nocapture','--test-threads=1'])
        calls={}
        for case,fn in re.findall(r'SPLIT-CALL regions::data_split::tests::(\w+) (web_\w+)',(work/'traced.log').read_text()):
            calls.setdefault(case,set()).add(fn)
        result['calls']={k:sorted(v) for k,v in sorted(calls.items())}
        if not result['code']:
            assert len(calls)==result['passed']>0
            result.update(skip.verify(result['calls'],owners))
        return result
    finally:
        for path,text in staged.items(): path.write_text(text)
        ref.write_text(original)
        data.write_text(saved)
