"""Compare captured failures with the unchanged Rust controls at fa6a2bcc."""
import json,re
from pathlib import Path
from controls import failed

def normalize(body):
    return re.sub(r'\$TMPDIR/\.tmp[A-Za-z0-9]+/', '$TMPDIR/.tmp/',
                  body.replace('$TMPDIR/reference/', '$STOCK/'))

def compare(web,routes):
    root=Path('oracle')
    original={}
    for path in sorted(root.glob('stock-controls*.txt')):
        original.update(failed(path.read_text()))
    for name,target in [('authored-data','authored_data'),('counter','browser_fixture')]:
        original.update(failed('     Running tests/'+target+'.rs \n'+(root/f'stock-{name}.txt').read_text()))
    current=failed('     '+web)
    def outcomes(left,right):
        result={'same':[],'different':[],'stock_only':[],'mixed_only':[]}
        for key in sorted(left.keys()|right.keys()):
            if key not in left: group='mixed_only'
            elif key not in right: group='stock_only'
            elif normalize(left[key])==normalize(right[key]): group='same'
            else:group='different'
            result[group].append('/'.join(key))
        return result
    def brief(text):
        return {('routes',name):detail for name,detail in re.findall(
            r"(?m)^thread '([^']+)' \(\d+\) panicked at (.+\n.*)",text)}
    return dict(method='Archived pinned stock runs. For web compare test stdout excluding thread ids, backtrace hints, roots and scratch directory names. For routes compare panic site and first diagnostic line.',
                web=outcomes(original,current),
                routes=outcomes(brief((root/'stock-routes.txt').read_text()),brief(routes)))

if __name__=='__main__':
    report=compare(*(Path('oracle',pkg+'.txt').read_text()
                     for pkg in ('exact-static-web','exact-web-routes-check')))
    print(json.dumps(report,indent=2))
