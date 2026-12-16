"""Client precedence and write history from the server at the pin."""
import json,shutil,random,struct
import group_runner as g
from traces import canonical
from wire import literal

def generate(seen):
    w=g.work
    src=g.rust/'contract/cli/src'
    data=(src/'forma_serve.rs').read_text()
    ops=(src/'forma_ops.rs').read_text()
    optional=ops[ops.index('pub(crate) fn optional('):ops.index('pub(crate) fn required(')]
    writer=data[data.index('    fn writer('):data.index('    /// The file a read names')]
    hello=data[data.index('    fn hello('):data.index("        // The design's files and digests")]
    clock=data[data.index('        self.next += 1;\n        let id'):data.index('        let inverse: Vec')]
    issue=data[data.index('        self.issued.insert('):data.index('        out["files"]')]
    retire=data[data.index('        if result.is_ok() {\n            self.issued.remove'):data.index('        result\n    }\n\n    /// Plan over')]
    limit=next(l for l in data.splitlines() if l.startswith('const ISSUED_LIMIT:'))
    body=limit+'\n'+optional+'\nimpl Server{\n'+writer+hello+'''Ok(Value::Null)}
    fn issue(&mut self,after:u32)->String{
        let inverse=vec![];
'''+clock+issue+'''id}
    fn finish(&mut self,id:String,ok:bool){
        let result=if ok{Ok(())}else{Err(())};
'''+retire+'}}\n'
    (w/'history_body.rs').write_text(body)
    shutil.copyfile(g.oracle/'history.rs',w/'history.rs')
    g.rustc('history','history-ref',deps=('serde_json',))
    rows=[]
    for n in (1,9,10,99,100,255,256,257,2**32-1,2**63,2**64-1):rows.append([['id',n-1]])
    for client in (None,False,{},1,'','writer','客户端'):
        rows.append([['write',{}],['hello',{'client':client}],['write',{}],['write',{'client':'override'}],
                     ['hello',{}],['write',{'client':None}],['write',{'client':client}],['hello',{'client':'x'}],
                     ['hello',{'client':False}],['write',{}]])
    batch=[]
    for r in seen:
        if 'request' in r:
            req=r['request']
            if req['method'] in ('hello','transaction','undo'):
                batch.append(['hello' if req['method']=='hello' else 'write',req])
    for i in range(0,len(batch),7):rows.append(batch[i:i+7])
    rows.append([['issue',0,i+1] for i in range(261)]+[['undo',1,True],['undo',6,False],['undo',6,True],['undo',261,True]])
    rng=random.Random(22241)
    for k in range(40):
        seq=0
        commands=[]
        for i in range(30):
            if rng.randrange(3)==0:commands.append(['undo',rng.randrange(seq+2),rng.choice([True,False])])
            else:
                delta=rng.randrange(5)
                commands.append(['issue',delta,i+1])
                seq+=delta+1
        rows.append(commands)
    (w/'history.ndjson').write_text(''.join(canonical(r)+'\n' for r in rows))
    lines=g.run(2,'reference_history',['./history-ref']).splitlines()
    out=[(g.oracle/'history.in').read_text()]
    for i,(commands,line) in enumerate(zip(rows,lines,strict=True)):
        answers=json.loads(line)
        out.append(f'\npub fn test_cli_history_{i}() -> bool:\n\tfacets no_gc, fuel\n')
        if commands[0][0]=='id':
            out.append(f'\treturn cli_history_id_check(n: {commands[0][1]+1},s: {literal(answers[0].encode())})\n')
        elif commands[0][0] in ('write','hello'):
            out.append('\tvar job=cli_forma_history()\n\tvar held: FixedArray[u8,256]=fixed_new()\n\tvar dst: FixedArray[u8,256]=fixed_new()\n')
            for (kind,req),answer in zip(commands,answers,strict=True):
                value=req.get('client')
                tag=7 if value==None else 6 if isinstance(value,str) else 3
                name=literal(value.encode() if tag==6 else b'')
                if kind=='hello':
                    out.append(f'\tif cli_forma_hello(edit job:,tag: {tag},name: {name},edit held: held.as_mut_slice())!={answer or 0}: return false\n')
                else:
                    n=len(answer.encode()) if isinstance(answer,str) else answer
                    out.append(f'\tif cli_forma_writer(job:,tag: {tag},name: {name},held: held.as_slice(),edit dst: dst.as_mut_slice())!={n}: return false\n')
                    if n>=0:out.append(f'\tif not dst.as_slice().eq_at(0,{literal(answer.encode())}): return false\n')
            out.append('\treturn true\n')
        else:
            encoded=b''.join(struct.pack('<B7H',kind=='issue',a,b,*expected) for (kind,a,b),expected in zip(commands,answers,strict=True))
            out.append(f'\treturn cli_history_check(s: {literal(encoded)})\n')
    (w/'history_test.lsrk').write_text(''.join(out))
