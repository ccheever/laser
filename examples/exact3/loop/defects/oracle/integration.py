from pathlib import Path
import shutil, os, re, json, subprocess

def suite(dst,env):
    result=[]
    for args in [['--lib','hourly::defects::'],['--test','defects_census']]:
        cmd=['cargo','test','--offline','--locked','-p','exact-loop',*args,'--','--test-threads=2']
        p=subprocess.run(cmd,cwd=dst,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        passed=sorted(set(re.findall(r'^test (\S+) \.\.\. ok$',p.stdout,re.M)))
        failed=re.findall(r'^test (\S+) \.\.\. FAILED$',p.stdout,re.M)
        print(args,len(passed),failed,flush=True)
        if not passed or (p.returncode and failed!=['defects_census']):
            print(p.stdout[-4000:])
            raise RuntimeError(cmd)
        if failed:
            assert '---- defects_census stdout ----' in p.stdout
            actual=p.stdout.split('---- defects_census stdout ----')[1].split('note:')[0]
            assert actual.split('\n\n')[-1].strip()==Path('oracle/stock-failure.log').read_text().split('\n\n')[-1].split('note:')[0].strip(),actual
        result.append(dict(command=' '.join(cmd),passed=passed,failed=failed))
    return result

def capture(dst,update):
    file=dst/'loop/src/defects.rs'
    orig=file.read_text()
    src=orig
    for name in ['judge','shape','witness','classify_run']:
        src=src.replace('fn '+name+'(', 'fn reference_'+name+'(')
    file.write_text(src+Path('oracle/capture.rs').read_text())
    output=dst.parent/'calls.jsonl'
    output.unlink(missing_ok=True)
    try:
        cases=suite(dst,dict(os.environ,DEFECTS_VECTORS=str(output)))
    finally:
        file.write_text(orig)
    lines=sorted(set(output.read_text().split('\n'))-{''})
    for line in lines: json.loads(line)
    fixture=Path('oracle/calls.jsonl')
    if update: fixture.write_text('\n'.join(lines)+'\n')
    assert lines==fixture.read_text().split('\n')[:-1],set(lines)^set(fixture.read_text().split('\n')[:-1])
    return cases

def install(dst,folder):
    src=dst/'loop/src/defects.rs'
    orig=src.read_text()
    def replace(start,end,value=''):
        nonlocal orig
        i=orig.index(start)
        j=orig.index(end,i+1)
        orig=orig[:i]+value+'\n'+orig[j:]
    replace('impl Defect {','/// One selected')
    replace('fn judge(', '/// The revision')
    replace('fn classify_run(', '/// Hourly')
    replace('fn witness(', 'fn write_records(')
    replace('use sha2::','use std::')
    replace('pub(super) fn wrapper_run_allowance(', 'pub fn run(')
    replace('    let mut platform = None;', '    // Held for', '    let [platform,id,record]=options(args)?;')
    replace('    let rows: Vec<_>', '    if rows.is_empty()', '    let rows=selected(&table,platform,id,false);')
    replace('    let mut executed:', '    let path = record', '    let (records,failures,interrupted,unavailable)=run_selected(root,&table,&rows,&units,&recorded,&interrupts,&revision,&tree)?;')
    replace('    // Hourly skips', '    Ok(json!')
    replace("fn candidate<'a>", '/// The revision')
    replace('fn write_records(', '#[cfg(test)]')
    src.write_text(orig+'\n'+'\n'.join(path.read_text() for path in sorted(Path('oracle/adapter').glob('*.rs'))))
    build=dst/'loop/build.rs'
    build.write_text(build.read_text().replace('fn main() {','''fn main() {
    println!("cargo:rustc-link-search=native={}",env!("LO_DEFECTS_BUILD"));
    println!("cargo:rustc-link-lib=static=defects");
    println!("cargo:rustc-link-lib=static=digest");
    println!("cargo:rerun-if-changed={}/libdefects.a",env!("LO_DEFECTS_BUILD"));
    println!("cargo:rerun-if-changed={}/libdigest.a",env!("LO_DEFECTS_BUILD"));'''))
    return dict(os.environ,LO_DEFECTS_ABI=str(folder/'abi/defects.rs'),
                LO_DIGEST_ABI=str(folder/'hash/digest.rs'),LO_DEFECTS_BUILD=str(folder))
