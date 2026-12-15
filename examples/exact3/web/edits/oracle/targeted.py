"""Test deliberate semantic faults separately. Build errors do not count."""
import json
import os
import subprocess

token_policy = 'if token: expected=3\n      if (before&7)!=expected'
faults = {
    'token_policy': (token_policy, token_policy.replace('expected=3','expected=1')),
    'coalesce': ('if parts[i]!=old[i]: return 2','if parts[i]==old[i]: return 2'),
    'unique_readers': ('if last.at(b)==mark: continue', 'if last.at(b)!=mark: continue'),
    'render': ('if (before&8)!=(after&8): return -8','if (before&8)==(after&8): return -8'),
    'delta': ('if token and omitted: return 3','if token or omitted: return 3'),
    'code': ('if size==10 and code[offset]==0:', 'if size==9 and code[offset]==0:'),
    'account': ('if count>0:\n      let _=base_map64', 'if count>1:\n      let _=base_map64'),
    'tables': ('web_edits_eq(a: values, b: next) and', 'web_edits_eq(a: values, b: next) or'),
    'union': ('if (id<split)!=(j<split): both=true','if (id<split)==(j<split): both=true'),
    'direct': ('and start>=lo and end<=hi', 'and start>lo and end<=hi'),
    'ordered_color': ('if parts[i*3]>=following:', 'if parts[i*3]>following:'),
    'selector': ('b"::-moz-range-thumb"', 'b"::-moz-range-track"'),
    'shift_key': ('b"filestartendlinecolumndelta"', 'b"filestartendlinecolumndelts"'),
}


def targeted(work):
    source = (work/'tests.lsrk').read_text()
    file = work/'seeded.lsrk'
    report = {}
    for name,(old,new) in faults.items():
        assert source.count(old) == 1, name
        file.write_text(source.replace(old,new))
        p = subprocess.run([os.environ['LASER'], 'test', file, '--json'],
                           cwd=work, text=True, stdout=subprocess.PIPE)
        result = json.loads(p.stdout)
        if result['ok'] or not result['failed']:
            raise RuntimeError('semantic mutation survived: '+name)
        if name=='token_policy':
            assert any(f['test']=='test_web_edits_token_render' for f in result['failures'])
        report[name] = result['failed']
        print('rejected', name, report[name], flush=True)
    return dict(command='laser test seeded.lsrk --json per oracle/targeted.py',
                failed_tests_by_seed=report, refused=len(report))
