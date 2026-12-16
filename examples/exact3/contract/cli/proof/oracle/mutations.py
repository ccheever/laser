import hashlib,json,os,shutil,subprocess,csv,shlex
from pathlib import Path
from boundary import checked
from replay import vectors
def stage(root,work):
    case=work/'faults'
    case.mkdir(exist_ok=True)
    shutil.copy(root.parent/'shared.lsrk',case)
    for name in ('lean_emitter.lsrk','lean_list.lsrk'):
        shutil.copy(root.parent/'shared'/name,case)
    shutil.copy(work/'tags.k',case)
    for path in ('selectors.lsrk','oracle/events.lsrk','oracle/queries.py','store.lsrk','sources.txt','oracle/mutant.py','oracle/join.py','vendor/base/text.lsrk','vendor/paths/root.lsrk',*(root/'sources.txt').read_text().splitlines()):
        (case/path).parent.mkdir(exist_ok=True,parents=True)
        shutil.copyfile(root/path,case/path)
    for f in ('cursor','radix','number','fields'):
        shutil.copy(work/(f+'.lsrk'),case)
    (case/'selected.k').write_text(vectors(root)+checked(work,[
        'change.0','after.0','settings.2','counter.3','ordered.0','modal.0','match-vocab.0','refusal7.4','counter.0','prop-types.0','enum-prop.0','gated-frame.0','send-in-branch.0','refusal3.4','refusal0.4','nested.2','choice.0','update.0','prop-sharing.3','device-facts.2','gate.0',
        'queue-then.0','tabs.0','slot-in-rows.2','wait-frame.0','match-stmt.0','texts.0']))
    return case

def fingerprint(root,name):
    # The short-loan regression only exercises sharing. Keep independent
    # results across compiler upgrades, but invalidate changed test inputs.
    inputs=[root/name,root/'oracle/mutant.py']
    if name=='selectors.lsrk':
        inputs.extend(root/'oracle'/f for f in ['events.lsrk','queries.py'])
    else:
        inputs.extend(root/'oracle'/f for f in ['literals.tsv','paths.tsv','types.tsv','checked.tsv','replay.py'])
        if name=='sharing.lsrk': inputs.append(root/'oracle/boundary.py')
    return hashlib.sha256(b''.join(hashlib.sha256(f.read_bytes()).digest() for f in inputs)).hexdigest()

def audit(root,work):
    saved=root/'evidence.json'
    previous={r['name']:r for r in json.loads(saved.read_text())['commands']} if saved.exists() else {}
    case=stage(root,work)
    result=[]
    for name in ['store.lsrk','selectors.lsrk',*(case/'sources.txt').read_text().splitlines()]:
        digest=fingerprint(root,name)
        prior=previous.get('audit_'+name,{})
        if prior.get('inputs_sha256')==digest and prior.get('code')==0:
            print('Retained',name,prior['compiler_pin'],flush=True)
            result.append(prior)
            continue
        runner='python3 -B oracle/mutant.py'+(' event' if name=='selectors.lsrk' else '')
        cmd=['kmutate',name,'--root','.','--run',runner,'--jobs','2','--max','3','--seed','63','--out',str(work/(name+'.tsv'))]
        proc=subprocess.run(cmd,cwd=case,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        print(name,proc.returncode,proc.stdout[-500:],flush=True)
        (work/(name+'.log')).write_text(proc.stdout)
        if proc.returncode not in (0,1): raise RuntimeError(proc.stdout[-500:])
        with (work/(name+'.tsv')).open() as source:
            cases=[{k:r[k] for k in ('line','was','became','result')} for r in csv.DictReader(source,delimiter='\t')]
        refused=sum(c['result']=='refused' for c in cases)
        assert len(cases)==3 and (proc.returncode!=0 or refused==3)
        result.append(dict(rung=2,name='audit_'+name,command=shlex.join(cmd[:-1])+' "$WORK/'+name+'.tsv"' ,
                           compiler_pin=os.environ['K_PIN'],inputs_sha256=digest,code=proc.returncode,seeded=len(cases),refused=refused,cases=cases))
    return result

if __name__=='__main__':
    audit(Path.cwd(),Path(os.environ['TMPDIR']))

# Accept a semantic refusal only when the test binary reports a wrong result.
# A compiler error, timeout, or exhausted Pilot run is insufficient here.
def semantic(root,work,run):
    from join import join
    good=join(root,work)
    rules=[
      ('literal','if c==10: return 110','if c==10: return 114',None),
      ('types','b".number"','b".string"',None),
      ('jobs','(.num 0x','(.num 0X','counter.0'),
      ('expressions','(.var $0)','(.var $1)','counter.0'),
      ('declarations','b".frame"','b".after"','gated-frame.0'),
      ('components','w.region=0','w.region=1','slot-in-rows.2'),
      ('program','presentation :=','presentationBad :=','modal.0'),
      ('enums','(.letE','(.letX','choice.0'),
      ('walk','if op==2:\n\t\t\tcode=-2','if op==2:\n\t\t\tcode=-1',None),
      ('sharing','index[first+1]=at','index[first+1]=pos','prop-sharing.3'),
      ('sharing',' or size>dst.len-pos-8','','prop-sharing.3'),
      ('sharing','at: pos-4','at: pos-3','prop-sharing.3'),
      ('shapes','base_compare(a:, b:)>=0','base_compare(a:, b:)>=-1','ordered.0'),
      ('entry','mode==8:','mode==9:',None),
      ('selectors','entry[0]!=3','entry[0]==3',None),
      ('render','if op==39: return cli_proof_put','if op==38: return cli_proof_put','prop-sharing.3'),
      ('store','info[2]=item.span.col','info[2]=item.span.line',None),
      ('io','b": "','b"- "',None),
      # R9 for the shared list turn: skip its item or close call, drop the
      # turn it returned, or skip the discard on a failure inside a list.
      ('walk','if not cli_list_supply(edit turn:, edit emitter: e, edit bytes:, operation:, index:, error: CLI_PROOF_NONE, text: b""): return -3','turn.next+=1','counter.0','_list_skipped'),
      ('walk','	lists[frame]=turn\n','	lists[frame]=lists.at(frame)\n','counter.0','_list_replaced'),
      ('walk','if cli_list_supply(edit turn:, edit emitter: e, edit bytes:, operation:, index:, error: as_u32(0-code), text: b""): return -2','if false: return -2','refusal2.4','_discard_skipped')]
    for rule in rules:
        stem,old,new,label=rule[:4]
        body=(root/(stem+'.lsrk')).read_text()
        assert old in body
        if stem=='selectors':
            from queries import event_case
            src=event_case(root,work,body.replace(old,new,1))
        elif stem=='store':
            (work/'store.lsrk').write_text(body.replace(old,new,1))
            src=good
        else:
            assert body in good
            src=good.replace(body,body.replace(old,new,1),1)
        tests='' if stem=='selectors' else vectors(root) if label is None else checked(work,[label])
        (work/'fault.lsrk').write_text(src+tests)
        suffix=rule[4] if len(rule)>4 else '_ranges' if old.startswith('index[') else '_name' if 'size>dst' in old else ''
        try:
            run(2,'semantic_'+stem+suffix,[os.environ['LASER'],'test','fault.lsrk','--json','--pilot-fuel','200000000'],True)
        finally:
            if stem=='store': shutil.copy(root/'store.lsrk',work)
        yield dict(file=stem+'.lsrk',was=old,became=new,case=label or 'primitive and private cases')
