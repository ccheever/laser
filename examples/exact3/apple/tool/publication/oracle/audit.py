"""Audit the checked-in inputs and assemble the comparison from fresh runs."""
import csv,hashlib,json,os,re,sys
from pathlib import Path as P
from mutate import sweep
import extra

def fingerprint(files):
    h=hashlib.sha256()
    for file in sorted(files):
        h.update(str(file).encode()+b'\0')
        h.update(file.read_bytes())
    return h.hexdigest()

def inputs():
    files=[p for p in P('oracle').rglob('*') if p.is_file() and p.suffix in ('.rs','.py','.lsrk','.js')]
    files+=[P('check.sh'),P('order'),P('../types.lsrk'),*P('.').glob('*.lsrk'),*P('vendor').rglob('*.lsrk')]
    files.extend(P('../symbols')/p for p in P('../symbols/order').read_text().splitlines())
    files.extend([P('../symbols/order'),P('oracle/vendor/images/order')])
    return fingerprint(files)

def inventory():
    records=list(csv.DictReader(P('coverage.csv').read_text().splitlines()))
    tree=P(os.environ['RUST_TREE'])
    with P('../GROUPS.tsv').open() as f:
        (group,)=[r for r in csv.DictReader(f,delimiter='\t') if r['group']=='publication']
    assert sorted(r['rust_path'] for r in records)==sorted(group['paths'].split(','))
    for r in records:
        assert int(r['rust_lines'])==len((tree/r['rust_path']).read_bytes().splitlines()),r
        for path in r['k_paths'].split(): assert P(path).is_file(),path
    return {str(n):dict(files=len([r for r in records if int(r['rung'])==n]),
                        lines=sum(int(r['rust_lines']) for r in records if int(r['rung'])==n))
            for n in range(4)}

def vendor():
    for f in P('vendor/stamp').glob('*.lsrk'):
        original=P('../../stamp')/f.name
        if original.is_file():assert f.read_bytes()==original.read_bytes(),f
    def select(file,name):
        raw=P('vendor/stamp/'+file+'.lsrk').read_text()
        return re.search(r'^(?:pub )?fn '+name+r'\(.*\n(?:\t.*\n)+',raw,re.M)[0]
    projected='\n'.join([select('lib','ast_eq'),select('plist','ast_put'),select('plist','ast_escape'),select('plist','ast_preferences')])
    assert P('stamp_projection.lsrk').read_text().split('\n',1)[1]==projected.replace('ast_eq(', 'at_publication_stamp_eq(')

def mutations():
    records={}
    for name in ['scheme','resident','publication','manifest','jobs','record','stamp_projection']:
        result=(extra.sweep if name in ('manifest','record','stamp_projection') else sweep)(name,False)
        rows=list(csv.DictReader(result['rows'],delimiter='\t'))
        assert len(rows)==40 and all(r['file']==name+'.lsrk' for r in rows)
        records[name]=dict(sha256=result['sha256'],command=result['command'],seeded=len(rows),
                           refused=sum(r['result']=='refused' for r in rows),
                           survivors=[r for r in rows if r['result']!='refused'])
    def key(row):
        return tuple(row[col] for col in ['file','line','was','became'])
    notes=list(csv.DictReader(P('mutation-survivors.tsv').read_text().splitlines(),delimiter='\t'))
    reasons={key(row):row['reason'] for row in notes}
    assert len(notes)==len(reasons)
    for result in records.values():
        for row in result['survivors']:
            assert row['result']=='SURVIVED', row
            row['reason']=reasons.pop(key(row),'')
    assert not reasons, 'obsolete equivalences'
    return records

def collect(work,data):
    def load(key):return json.loads((work/(key+'.json')).read_text())
    stock,linked=load('stock'),load('linked')
    assert len(stock)==len(linked)==4
    errors=[]
    assert len(data['stock_sdk'])==len(data['sdk'])
    for ref,k in zip(stock+data['stock_sdk'],linked+data['sdk']):
        for key in ['command','status','failures','passed','failed','ignored','filtered']:
            if key not in ref or key not in k or k[key]!=ref[key]:
                errors.append([ref['command'],key,ref.get(key),k.get(key)])
        if ref['status'] and (not ref['failures'] or not ref.get('failed')):
            errors.append('stock failed outside tests')
        if 'ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result' in ref['failures']:
            for row in (ref,k):
                if 'Swift has 23066 lines, ceiling 23000' not in row.get('output',''):
                    errors.append('Swift diagnostic changed or missing')
        if 'resident_tests::replacement_compile_refusal_leaves_no_output' in ref['failures']:
            for row in (ref,k):
                if 'design/ink.forma:0:0 [forma-unreadable]' not in row.get('output',''):
                    errors.append('iOS design diagnostic changed or missing')
    peers=load('peers')
    if any(x['status'] for x in peers) or peers[0].get('passed')!=3:errors.append('image or symbol test failed')
    if sys.platform=='darwin' and peers[1].get('passed')!=2:errors.append('missing carrier map tests')
    data.update(input_sha256=inputs(),coverage=inventory(),mutations=mutations(),rust_oracle=load('oracle'),
                integration=dict(stock=stock,linked=linked,focused=peers,differences=errors,
                                 excluded=['PID 1 signal','carrier_close_and_url_validation (loopback)'],
                                 rung3=False))
    data['checks']=[dict(row,step=label,exit=row['status']) for label,group in
                    [('stock',stock),('linked',linked),('focused',peers),('stock_sdk',data['stock_sdk']),('sdk',data['sdk'])] for row in group]
    if sys.platform=='darwin' and [row.get('passed',0)+row.get('failed',0) for row in data['sdk']]!=[1,3]:
        errors.append('incomplete local SDK replay')
    if any(not r['reason'] for m in data['mutations'].values() for r in m['survivors']):
        errors.append('unresolved mutation survivor')
    if data['rust_oracle']['status']: errors.append('Rust oracle failed')
    return errors
