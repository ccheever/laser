import collections, json, os, shutil, re, subprocess
from pathlib import Path

def install(dest,folder):
    src=dest/'loop/src'
    shutil.copy(folder/'abi/cli.rs',src)
    for path in Path('oracle/adapter').glob('*.rs'):
        if path.name!='main.rs':
            shutil.copy(path,src/('kmeasure.rs' if path.name=='measure.rs' else path.name))
    # key_compatibility.rs hashes the shipping source as fixture data.
    # Leave those bytes intact but change the compiled module path.
    # Consume the units group's existing transport unchanged. The module
    # has access to the catalog's private fields, including the gate tag.
    budget=src/'units/budget.rs'
    wire=Path('../units/oracle/report_data.rs').read_text()
    budget.write_text(budget.read_text()+'\n'+wire+"""
impl Units {
    pub(crate) fn cli_catalog(&self) -> (Vec<u64>, Vec<u8>, Vec<u8>) {
        lo_report_catalog(self)
    }
}
""")
    lib=src/'lib.rs'
    lib.write_text(lib.read_text().replace('pub mod measure;', '#[path="kmeasure.rs"]\npub mod measure;'))
    main=src/'main.rs'
    stock=main.read_text()
    main.write_text(Path('oracle/adapter/main.rs').read_text()+'\n'+stock[stock.index('#[derive(Default)]'):stock.index('fn main()')])
    return dict(RUSTFLAGS='-C overflow-checks=yes --cfg cli_checked -L native='+str(folder)+' -l static=cli')

filters=['historical_dispatcher_priority_is_keyed_by_command_and_preparation',
    'prepare_command_classification','selection_cli_prices_and_renders_with_one_projection',
    'measuring_an_hourly_row_reads_a_shared_blocking_command_under_blocking_rules',
    'hourly_format_drift_refuses_growth_and_errors_but_accepts_shrinkage',
    'each_bun_invocation_is_judged_by_its_last_summary']

def trace_calls(binding, path):
    # Record actual K entries reached through the handwritten adapters.
    # Include child binaries even when their launchers clear the environment.
    def observer(match):
        filename=json.dumps(str(path),ensure_ascii=False)
        return match[0]+f"""
    {{
        use std::io::Write as _;
        let mut trace = std::fs::OpenOptions::new().create(true).append(true)
            .open({filename}).unwrap();
        trace.write_all(b"{match[1]}\\n").unwrap();
    }}"""
    pattern=r'    let st = unsafe \{ laser_lo_cli_(\w+)\(.*?\) \};'
    text,n=re.subn(pattern,observer,binding.read_text())
    assert n
    binding.write_text(text)


def suites(cargo,overlay,folder):
    reports={}
    for name in ('stock','adapter'):
        dest=overlay(name)
        extra=install(dest,folder) if name=='adapter' else {}
        trace=dest.parent/'focus-calls.log'
        if name=='adapter':
            trace.unlink(missing_ok=True)
            trace_calls(dest/'loop/src/cli.rs',trace)
        extra['CARGO_TARGET_DIR']=str(dest.parent/('focus-'+name+'-build'))
        reports[name]=[]
        groups=[['--bin','exact-loop','--test','operation','--'],['--lib','--',*filters]]
        for args in groups:
            cmd=[*cargo,*args,'--test-threads=1']
            p=subprocess.run(cmd,cwd=dest,env=dict(os.environ,**extra),text=True,
                             stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            log=p.stdout
            (dest.parent/(name+str(len(reports[name]))+'.log')).write_text(log)
            found=re.findall(r'^test (\S+) \.\.\. (ok|FAILED|ignored)',log,re.M)
            failed=sorted(n for n,r in found if r=='FAILED')
            if not found or (p.returncode and not failed):
                print(log[-3000:])
                raise RuntimeError(cmd)
            reports[name].append(dict(command=' '.join(cmd),passed=sum(r=='ok' for _,r in found),
                ignored=sum(r=='ignored' for _,r in found),failures=failed,cases=sorted(n for n,_ in found)))
            print(name,len(found),'tests, failures',failed,flush=True)
    assert reports['stock']==reports['adapter']
    calls=collections.Counter(trace.read_text().splitlines())
    assert {'step','rank','project','pending','reading','batch','selections'} <= set(calls), calls
    reports['binding_calls']=dict(sorted(calls.items()))
    return reports
