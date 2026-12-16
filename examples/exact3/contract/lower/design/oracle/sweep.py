"""K mutation samples with test-level witnesses and exact input identity."""
import csv,hashlib,json,os,shutil,subprocess
from pathlib import Path
from design_replay import replay
from join_design import root,siblings,fingerprints

tags={'scale_tokens':'scale_names scale_batch','theme_color':'paint','scope_lookup':'scope_ident','declared':'declared','scan_fonts':'font_frame','role_rows':'role_rows','file_input':'document','forest':'walk classrows','visits':'read','conditions':'condition','mentions':'mentions','messages':'pkgerr','origins':'origin','index':'keys','read':'read','packages':'span base ns merge reference','retained':'retain carry','bind':'fold bind profiles','roles':'role admit mode','literals':'literals','scheme':'scheme','theme':'lint pins leaves kind number measure profile','scan':'words expr selected'}

def sha(data):
    return hashlib.sha256(data).hexdigest()

def inputs(work,source,rows,p,pin):
    keys=tags[Path(p).stem].split()
    chosen=[row for row in rows if (json.loads(row)[0] in keys if row.startswith('[') else p=='packages.lsrk')]
    assert chosen
    tests=replay(chosen)
    deps=dict(joined=sha(source.encode()),imports=fingerprints(work),
              runner=sha((root/'oracle/trial.py').read_bytes()))
    stamp=dict(pin=pin['pins']['laser'],source=sha((root/p).read_bytes()),tests=sha(tests.encode()),
               vectors=sha('\n'.join(chosen).encode()),graph=sha(json.dumps(deps,sort_keys=True).encode()))
    return tests,stamp

def sample(work,source,p,tests,stamp,seed=1121):
    parts=(root/'sources.txt').read_text().split()
    body='\n'.join((root/name).read_text() for name in parts)
    assert source.endswith(body)
    folder=work/('sweep-'+p+'-'+str(seed))
    if folder.exists(): shutil.rmtree(folder)
    trial=folder/'seed'
    trial.mkdir(parents=True)
    for name in parts+siblings():
        shutil.copyfile((root if name in parts else work)/name,trial/name)
    (trial/'prefix').write_text(source[:-len(body)])
    (trial/'tests').write_text(tests)
    for src in ['sources.txt','oracle/trial.py']:
        shutil.copy(root/src,trial)
    action='if [ -f "${LANE_ROOT:-}/lane-env.sh" ]; then . "$LANE_ROOT/lane-env.sh"; fi; python3 -B trial.py'
    args=['kmutate',p,'--root','.','--seed',str(seed),'--max','4','--out',str(folder/'samples.tsv'),'--run',action]
    proc=subprocess.run(args,cwd=trial,env=dict(os.environ,TMPDIR=str(folder),DESIGN_OBSERVATIONS=str(folder)),capture_output=True,text=True)
    (folder/'kmutate.log').write_text(proc.stdout+proc.stderr)
    table=verify_runs(folder,p,source,tests)
    assert not proc.returncode,proc.stderr
    return dict(stamp,command=' '.join(args).replace(str(folder),'$TRIAL'),cases=table)

def verify_runs(folder,p,source,tests):
    # kmutate writes its TSV in source order, not execution order.
    # Match the exact changed byte string, including repeated operators.
    table=list(csv.DictReader((folder/'samples.tsv').open(),delimiter='\t'))
    original=(root/p).read_text()
    start=source.rindex(original)
    logs={q.stem:q for q in folder.glob('?'*64+'.log')}
    baseline=json.loads(logs.pop(sha((source+tests).encode())).read_text())
    assert baseline['ok'] and baseline['passed'] and not baseline['entry_errors']
    lines=original.splitlines(True)
    assert len(table)==4
    for row in table:
        assert row['file']==p
        index=int(row['line'])-1
        line=lines[index]
        assert line.strip()==row['source']
        if row['became']=='(removed)':
            row['became']=''
            row['was']+=' '
        offsets=[i for i in range(len(line)) if line.startswith(row['was'],i)]
        matched=[]
        for i in offsets:
            pos=start+sum(map(len,lines[:index]))+i
            key=sha((source[:pos]+row['became']+source[pos+len(row['was']):]+tests).encode())
            if key in logs: matched.append((key,i))
        assert len(matched)==1,(row,matched)
        key,i=matched[0]
        report=json.loads(logs.pop(key).read_text())
        entry,=report['entries']
        failed=[t['name'] for t in entry['tests'] if t['status']=='failed']
        if entry['status']=='rejected':
            assert report['entry_errors'] and entry['error'] and not failed
            status='rejected'
        else:
            assert entry['status']=='complete' and not report['entry_errors'] and not report['fuel_exhausted']
            assert len(failed)==report['failed'] and report['ok']==(not failed)
            status='refused' if failed else 'survived'
        assert row['result'].lower()==('survived' if status=='survived' else 'refused'),row
        row.update(result=status,tests=len(entry['tests']),failures=failed,column=i+1,suite=key)
    assert not logs
    survivors=[row for row in table if row['result']=='survived']
    if survivors: raise RuntimeError((p,survivors))
    assert any(row['result']=='refused' for row in table)
    return table

def validate(rec,p):
    cases=rec['cases']
    assert len(cases)==4 and all(row['file']==p and row['result'] in ('refused','rejected') for row in cases)
    for row in cases:
        assert (row['tests']>0)==(row['result']=='refused')==bool(row['failures'])
    return sum(row['result']=='refused' for row in cases)

def receipt(record,p,stamp):
    # The lead requested new draws only for edited files. Preserve the
    # entire historical sample and authenticate its translation to this
    # graph separately. challenge.py executes every compiled witness.
    if all(record.get(k)==v for k,v in stamp.items()):
        return [row['suite'] for row in record['cases']]
    if any(record.get(k)!=stamp[k] for k in ('pin','source','vectors')):
        return None
    path=root/'oracle/replays.json'
    if not path.exists(): return None
    translated=json.loads(path.read_text()).get(p,{})
    if any(translated.get(k)!=v for k,v in stamp.items()): return None
    if translated['original']!=sha(json.dumps(record,sort_keys=True).encode()): return None
    assert len(translated['suites'])==len(record['cases'])
    return translated['suites']

def sweep(work,source,rows,pin,commands,selected):
    path=root/'oracle/mutations.json'
    records=json.loads(path.read_text()) if path.exists() else {}
    counts={}
    for p in selected or (root/'sources.txt').read_text().split():
        tests,stamp=inputs(work,source,rows,p,pin)
        old=records.get(p,{})
        fresh=selected or receipt(old,p,stamp) is None
        if fresh:
            records[p]=sample(work,source,p,tests,stamp)
            path.write_text(json.dumps(records,indent=2)+'\n')
        counts[p]=validate(records[p],p)
        mode='executed' if fresh else 'recorded'
        commands['mutate_'+p]=mode+' '+records[p]['command']
        print(mode,p,counts[p],'test refusals,',4-counts[p],'compiler rejections',flush=True)
    return counts
