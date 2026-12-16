"""Call the optimized native archive from the pin's own private Rust modules."""
import check as c
from pathlib import Path
import os,sys,shutil,re,json,subprocess

def run(tree,work,count):
    fixture=c.overlay(tree)
    folder=fixture/'loop/src/hourly'
    graph=work/'records'
    for f in ('dispatch.rs',):
        shutil.copy(graph/'abi'/f,folder)
    for f in ('catalog.rs','record.rs','pick.rs','allowance.rs'):
        shutil.copy(c.root/'oracle/adapter'/f,folder)
    shutil.copy(c.root/'oracle/selection_cases.rs',folder)
    shutil.copy(c.root/'oracle/allowance_cases.rs',folder)
    with (folder/'timings.rs').open('a') as out: out.write(Path('oracle/timing_sample.in').read_text())
    original=(folder.with_suffix('.rs')).read_text()
    start=original.index('    let awaited_rows: Vec<_>')
    end=original.index('    let path = logs::publish',start)
    test=Path('oracle/generated.rs').read_text().replace('    // ORIGINAL_RECORD',original[start:end])
    (folder/'generated.rs').write_text(test)
    with (folder.with_suffix('.rs')).open('a') as out: out.write('\n#[cfg(test)] mod generated;\n')
    rows=(folder/'platform_tests.rs').read_text().split('fn hourly_partition_keeps_the_order_of_commands_and_grouped_rows()')[1].split('r#"')[1].split('"#')[0]
    (folder/'dispatch_rows.txt').write_text(rows)
    build=fixture/'loop/build.rs'
    build.write_text(build.read_text().replace('fn main() {',f'''fn main() {{
        println!(r"cargo:rustc-link-search=native={graph}");
        println!("cargo:rustc-link-lib=static=dispatch");'''))
    env=dict(os.environ,CARGO_PROFILE_TEST_DEBUG='0',CARGO_TARGET_DIR=str(work/'oracle-target'),LO_CASE_COUNT=str(count))
    cmd=c.cargo[:-1]+['--','lo_dispatch_generated','--nocapture','--test-threads=1']
    log=work/'generated.log'
    with log.open('w') as stream:
        p=subprocess.run(cmd,cwd=fixture,env=env,stdout=stream,stderr=subprocess.STDOUT)
    output=log.read_text()
    if p.returncode: raise RuntimeError(output[-2500:])
    n,seed=re.search(r'DISPATCH_GENERATED (\d+) (\d+)',output).groups()
    assert int(n)==count and '1 passed; 0 failed' in output
    return dict(command=' '.join(cmd),seed=hex(0x9ed1884b),final_state=seed,each=int(n),
                comparisons=['associate','record','charges','log_end','processor','record_error','phase_error','resolve','record_stem','parse','spelling','allowance','extend','option'])

if __name__=='__main__':
    print(run(Path(os.environ['RUST_TREE']),c.work,int(sys.argv[1])))
