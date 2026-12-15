"""Compare recorded errors without converting any failed suite into a pass."""
import hashlib,json,os,re
from pathlib import Path

def load(name):
    return json.loads(Path(name).read_text())

def panics(data):
    text=Path(data['output']).read_text()
    # Logs use tokens for workspaces. Normalize just the temporary root
    # before a random .tmp component. Keep the relative path and message.
    text=re.sub(r'\$(?:CARGO_TARGET_DIR|LANE_ROOT/scratch/[^"\s]+)/viewport/(?=\.tmp[a-zA-Z0-9]+/)', '$WORK/', text)
    entries=re.findall(r'(?ms)^---- (.+?) stdout ----\n(.*?)(?=^---- |^failures:|\Z)',text)
    result={}
    for name,entry in entries:
        match=re.search(r'panicked at ([^\n]+)\n([^\n]+)',entry)
        assert match and name not in result,name
        result[name]=[re.sub(r'\.tmp[a-zA-Z0-9]+/', '.tmp/', line) for line in match.groups()]
    assert len(result)==data['failed'] and sorted(result)==sorted(data['failed_tests'])
    return result

def main():
    evidence=load('evidence.json')
    audit=load('oracle/audit.json')
    stock=load('oracle/stock-failures.json')
    body='\n'.join(Path(p).read_text() for p in Path('order').read_text().splitlines())
    sha=hashlib.sha256(body.encode()).hexdigest()
    assert sha==evidence['rung1']['sha256']==audit['sha256']==load('oracle/refusal-faults.json')['sha256']
    assert evidence['compiler_pin']==audit['compiler']==os.environ['K_PIN']
    assert evidence['rust_pin']==os.environ['EXACT3_PIN']
    assert stock['all_ran'] and stock['cases']==stock['failed']
    report=dict(sha256=sha,compiler=audit['compiler'],rust=evidence['rust_pin'])
    for suite,reference in [('exact-web-routes-check',evidence['rung2']['stock']['routes']),
                            ('exact-static-web',stock)]:
        actual=panics(evidence['rung3'][suite])
        expected=panics(reference)
        report[suite]=dict(stock=len(expected),linked=len(actual),different=[
            k for k in sorted(set(actual)|set(expected)) if actual.get(k)!=expected.get(k)])
    def keys(changes):
        return [[r[k] for k in ('file','line','class','was','became','source')] for r in changes]
    before=load('oracle/audit/seed1879-before.json')
    after=load('oracle/audit/seed1879-after.json')
    assert keys(before)==keys(after)==keys(evidence['rung2']['mutations'])
    report['sample']=dict(seed=1879,total=len(after),
        first=sum(r['result']=='refused' for r in before),repeat=sum(r['result']=='refused' for r in after))
    assert all(r['result']=='refused' for r in after)
    # A follow-up never rewrites the earlier outcomes or their failure list.
    evidence['supplement']={
        'commands':['./check.sh mutations','./check.sh recheck','./check.sh compare'],
        'sha256':sha,'mutations':report['sample'],'audit':audit,
        'diagnostics':'oracle/comparison.json'}
    Path('evidence.json').write_text(json.dumps(evidence,indent=2)+'\n')
    Path('oracle/comparison.json').write_text(json.dumps(report,indent=2)+'\n')
    assert not any(report[k]['different'] for k in report if k.startswith('exact-')),report

if __name__=='__main__': main()
