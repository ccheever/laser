"""Replay the request sequence, returning completions from stock CLI observations."""
import json,subprocess

def cli_case(args,ids,status,stdout,stderr,size,lines,array,literal,check):
    offsets=[0]
    for s in args: offsets.append(offsets[-1]+len(s.encode()))
    ends=array(lines,'ends',offsets)
    lines.extend(['var st: FixedArray[u32, 6]=fixed_new()', 'var buf: FixedArray[u8, 128]=fixed_new()',
                  'var msg: FixedArray[u8, 2048]=fixed_new()', 'let args='+literal(''.join(args))])
    def step(prev,req,index=None):
        check(f'cl_step(args:, ends: {ends}, result: {prev}, edit state: st.as_mut_slice(), edit answers: buf.as_mut_slice())',req)
        if index is not None: check('st[1]',index)
    def message(req,index,detail=''):
        arg=args[index] if args else ''
        msg=stderr.rstrip('\n')
        check(f'cl_message(request: {req}, arg: {literal(arg)}, detail: {literal(detail)}, edit dst: msg.as_mut_slice())',len(msg.encode()))
        lines.append(f'if not msg.as_slice().eq_at(0,{literal(msg)}): return false')
    def finish():
        step(0,9)
        check('st[5]',status)
        if stdout:
            check('st[4]',len(stdout))
            lines.append(f'if not buf.as_slice().eq_at(0,{literal(stdout)}): return false')
        return lines+['return true']
    if len(args)<2:
        step(0,10)
        message(10,0)
        return finish()
    query=args[0].startswith('--has-') or args[0]=='--tier2-text'
    font=len(args)==3 and args[0]=='--font-stacks'
    idx=len(args)-1 if query else int(font)
    step(0,1,idx)
    if stderr.startswith('read '):
        step(2,12,idx)
        message(12,idx,stderr.rstrip('\n').split(': ',1)[1])
        return finish()
    step(0,2,idx)
    if stderr.startswith('decode '):
        step(2,13,idx)
        message(13,idx,stderr.rstrip('\n').split(': ',1)[1])
        return finish()
    if query:
        prev=0
        answers=stdout.split()
        for i,q in enumerate(ids[:-1]):
            if q is None:
                step(prev,11,i)
                message(11,i)
                return finish()
            step(prev,q,i)
            if status==1:
                step(2,16,i)
                message(16,i,stderr.rstrip('\n'))
                return finish()
            prev=int(answers[i]) if answers else 0
            if q==21: prev=1-prev
            if q==25: check("st[3]",23)
            if q==38 and prev:
                step(1,7,i)
                message(7,i,stderr.rstrip('\n').split(': ',1)[1])
                prev=0
        step(prev,6)
    elif font:
        step(0,3)
        if size is not None: step(1,5,2)
        step(0,6)
    else:
        step(0,4)
        check('st[3]',sum(1<<i for i,opt in enumerate(['--images','--tier2','--app-module-development']) if opt in args[2:]))
        if stderr.startswith('core link refused:'):
            step(2,15)
            message(15,0,stderr.rstrip('\n').split(': ',1)[1])
        else:
            step(0,5,1)
            if status:
                step(2,14)
                message(14,1,stderr.rstrip('\n').split(': ',1)[1])
    return finish()

def compare(root,work,candidate):
    count=0
    for line in (root/'oracle/vectors.jsonl').read_text().splitlines():
        row=json.loads(line)
        if row[0]!='cli':continue
        args=row[1]
        def invoke(exe):
            file=work/'result'
            file.unlink(missing_ok=True)
            r=subprocess.run([str(exe),*args],capture_output=True,cwd=work)
            return r.returncode,r.stdout,r.stderr,file.read_bytes() if file.exists() else None
        assert invoke(work/'stock')==invoke(candidate),args
        count+=1
    assert count>0
    return count
