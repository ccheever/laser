"""Check that each real adapter uses K's answer, even after a successful call.

Inject a distinguishable result only in a second build of the installed CLI.
For every entry, the same command must (1) match stock without injection,
(2) expose the injected result and (3) lose that marker if the adapter runs
the original Rust command after K returns. The latter build visits K and
therefore defeats checks based on call counts alone.
"""
import json, os, re, shutil, subprocess
from group_runner import work, rust, target, rustc, evidence, run, oracle


def consumers(tree):
    base=tree/'contract/cli'
    src=base/'src'
    dest=base/'command-probe'
    if dest.exists():
        shutil.rmtree(dest)
    shutil.copytree(src,dest)
    calls=set()
    for path in ('main.rs','build.rs','verify.rs','build/ts.rs'):
        calls.update(re.findall(r'\bk_(\w+)::(cli_\w+)\(', (src/path).read_text()))
    changes={
        'cli_main':'job[0]=2;job[1]=2;out_ret=2;',
        'cli_command_usage':'dst[0]=b\'!\';',
        'cli_command_stdout':'out_ret=0;',
        'cli_verify_run':'meta[9]=7;',
        'cli_build_step':'if ticket[3]==0 {ticket[9]=7;}',
        'cli_build_report':'dst[0]=b\'!\';',
        'cli_command_ts_path':'if out_ret>0 {dst[0]=b\'!\';}',
        'cli_command_ts_request':'if out_ret>0 {dst[0]=b\'!\';}',
        'cli_command_ts_reply':'if out_ret>=3 {dst[ends[2] as usize-1]=99;}',
        'cli_command_ts_build':'if out_ret>0 {bytes[out_ret as usize-1]=b\'X\';}',
        'cli_command_ts_publish':'ids[2]=ids[0];',
    }
    assert set(changes)=={entry for _,entry in calls},calls
    for module,entry in sorted(calls):
        path=dest/('k_'+module+'.rs')
        code=path.read_text()
        at=code.index('    Ok(out_ret)',code.index('pub fn '+entry+'('))
        code=code[:at]+f'    if crate::injected("{entry}") {{'+changes[entry]+'}\n'+code[at:]
        path.write_text(code)
    with (dest/'main.rs').open('a') as out:
        out.write((oracle/'consumer.rs').read_text())
    deps=('contract_lower','contract_syntax','contract_types','exact_plan',
          'exact_kernel_style','exact_forma','serde_json','sha2','libc','serde','regex')
    rustc(str(dest/'main'),'probe_command','--crate-name','contract','-Lnative=.',
          '-Copt-level=0','--cfg','feature="ts-imports"',deps=deps)
    shutil.rmtree(dest)
    cases=work/'consumer-cases'
    cases.mkdir(exist_ok=True)
    app=cases/'app.contract'
    pack=cases/'tools/bin'
    pack.mkdir(parents=True,exist_ok=True)
    driver=pack/'exact-ts-build'
    driver.write_text((oracle/'probe_driver.py').read_text())
    driver.chmod(0o755)
    fixture=(rust/'contract/cli/tests/it/build_warnings.rs').read_text()
    simple=json.loads(re.search(r'    let source = (".*");',fixture)[1])
    module=(rust/'apps/web-fixture/data/app.contract').read_text()
    stock=target/'release/contract'
    command=work/'probe_command'
    seen=[]
    for mod,key in sorted(calls):
        ts=key.startswith('cli_command_ts_')
        args={
            'cli_main':['--help'],
            'cli_command_usage':['--help'],
            'cli_command_stdout':['build','--json'],
            'cli_verify_run':['verify','--help'],
        }.get(key,['build','app.contract','--json','-o','out.plan','--map'])
        app.write_text(module if ts else simple)
        if ts:
            (cases/'app.ts').write_text('export function countLetters(text: string): number { return text.length; }\n')
        else:
            (cases/'app.ts').unlink(missing_ok=True)
        def observe(bin,mode):
            marker=cases/'visited'
            marker.unlink(missing_ok=True)
            for file in ('out.plan','out.plan.map.json','out.plan.admission.json','app.bundle.json','app.bundle.mjs','app.ibc','app.contract.d.ts'):
                (cases/file).unlink(missing_ok=True)
            env=dict(os.environ,EXACT_ROOT=str(rust),EXACT_TS_TOOLS_DIR=str(pack.parent),
                     PROBE_ENTRY=key,PROBE_MODE=mode,PROBE_STOCK=str(stock))
            p=subprocess.run([bin,*args],env=env,cwd=cases,capture_output=True)
            ibc=cases/'app.ibc'
            if mode: assert marker.read_text()==key
            return p.returncode,p.stdout,p.stderr,(ibc.read_bytes() if ibc.exists() else None)
        normal=observe(stock,'')
        assert normal[0]==(2 if key=='cli_command_stdout' else 0),(key,normal)
        if ts: assert normal[3]==b'IBC0\x02\x00ok'
        actual=observe(command,'')
        assert normal==actual,(key,normal,actual)
        changed=observe(command,'alter')
        assert changed!=normal and changed[0]>=0 and changed[0]!=101,(key,changed)
        replaced=observe(command,'stock')
        assert replaced==normal and replaced!=changed,(key,replaced,normal)
        seen.append(dict(entry=key,argv=args,exit=normal[0],altered_exit=changed[0],substitution_refused=True))
        print(key,'rejected Rust substitution')
    evidence['adapter_consumers']=dict(cases=seen,entries=len(calls),refused=len(seen))
