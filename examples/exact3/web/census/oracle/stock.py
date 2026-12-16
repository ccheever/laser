"""Compare Cargo failures by test name with the lead and local Rust controls."""
import json
from pathlib import Path
import re
import shlex


def names(log):
    return set(re.findall(r'(?m)^---- (\S+) stdout ----$',log))


def sites(log):
    return dict(re.findall(r"(?m)^thread '([^']+)' .*?panicked at ([^\n]+):$",log))


def compare(work,stage,clean):
    from integration import command, execute
    stock=json.loads(Path('../stock.json').read_text())
    for package in ['exact-static-web','exact-web-routes-check']:
        suite=stage[package]
        actual=Path(suite['failure_output']).read_text() if 'failure_output' in suite else ''
        original=(Path('..')/stock[package]['output']).read_text()
        before,after=names(original),names(actual)
        assert len(before)==stock[package]['stock']
        detail=suite['stock_comparison']=dict(lead=sorted(before),mixed=sorted(after),
            only_lead=sorted(before-after),only_mixed=sorted(after-before),local=[])
        a,b=sites(original),sites(actual)
        detail['changed_sites']=sorted(k for k in before&after if a.get(k)!=b.get(k))
        # The shared controls only cover the names observed by the lead.
        # Collect additional failures against the same original crate on this host.
        remaining=after-before
        if remaining:
            targets={}
            for part in re.split(r'(?m)(?=^ *Running [^\n]+\.rs \()',actual):
                cases=names(part)&remaining
                if not cases: continue
                name=re.match(r'\s*Running ([^\n]+\.rs) \(',part)[1]
                targets.setdefault(name,set()).update(cases)
            for index,(target,cases) in enumerate(targets.items()):
                flags=['--lib'] if target.endswith('src/lib.rs') else ['--test',Path(target).stem]
                cmd=command(package,flags+['--','--exact',*sorted(cases)])
                stage['commands'].append(clean(shlex.join(cmd)))
                label=f'stock-{package}-{index}'
                log,exit_code=execute(work,work/'oracle-tree',label,cmd)
                checked=names(log)
                summary=re.findall(r'(?m)^test result: \w+\. (\d+) passed; (\d+) failed; (\d+) ignored',log)
                path=Path('oracle/failures')/(label+'.txt')
                path.write_text('\n'.join(line.rstrip() for line in clean(log).splitlines()).strip()+'\n')
                row=dict(target=target,cases=sorted(cases),exit=exit_code,failed=sorted(checked),output=str(path))
                detail['local'].append(row)
                assert len(summary)==1 and sum(map(int,summary[0]))==len(cases),row
                assert len(checked)==int(summary[0][1]) and checked<=cases,row
                assert exit_code==(101 if checked else 0),row
                remaining-=checked
        detail['unmatched']=sorted(remaining)
