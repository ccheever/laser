"""Read requests with a scripted fold, compilation boundary and exporter."""
import json,shutil,itertools
import group_runner as g
from traces import canonical
from wire import literal
from reply import actions

def generate(seen):
    w=g.work
    src=(g.rust/'contract/cli/src/forma_serve.rs').read_text()
    data=(g.rust/'contract/cli/src/forma_import.rs').read_text()
    start=data.index('pub(crate) fn marks_only(')
    (w/'marks.rs').write_text(data[start:data.index('\n}',start)+2])
    handle=src[src.index('    fn handle('):src.index('    /// A write\'s reply,')]
    lookup=src[src.index('    fn lookup('):src.index('    /// The name [')]
    export=src[src.index('    fn export('):src.index('    /// Where the app')]
    uses=src[src.index('    fn uses('):src.index('            return crate::forma_explain::icon_uses')]
    uses=uses.replace('let icon =','stage(11,IO.with(|x|x.borrow().kind as i32))?;let icon =')
    motion=src[src.index('        let motion = folding.tokens'):src.index('            let aliased: Vec<String>')]
    uses+='''            return mark(21);
        }
        mark(13)?;
        mark(14)?;
'''+motion+'''            mark(15)?;mark(16)?;mark(17)?;mark(18)?;
        }else{mark(16)?;mark(17)?;mark(19)?;}
        mark(20)
    }
'''
    (w/'reads.rs').write_text('impl Server{\n'+handle+lookup+export+uses+'}\n')
    shutil.copyfile(g.oracle/'read.rs',w/'read.rs')
    g.rustc('read','read-ref',deps=('serde_json',))
    rows=[]
    for action in (1,2,3,4,7,10,11,12,13):
        for on in (True,False):
            req=dict(method=actions[action],paths=on,keep=on,marks=[],kind='dtcg')
            if on:req['tokens']=None
            for fail in (0,1,2,8,9,22,23,24,25,27,29,30,31,33,34,35,36):
                rows.append([req,0,fail])
    for kind in range(5):
        for f in ('other','app.forma'):
            for fail in (0,6,7,8,9,10,12,15,16,17,18,19,21):
                rows.append([dict(method='uses',file=f),kind,fail])
    (w/'read.ndjson').write_text(''.join(canonical(r)+'\n' for r in rows))
    lines=g.run(2,'reference_read',['./read-ref']).splitlines()
    out=[(g.oracle/'read.in').read_text()]
    known=set()
    for (req,_,_),line in zip(rows,lines,strict=True):
        trace,failed=json.loads(line)
        encoded=bytes(v for op,r in trace for v in [op,r+1])
        action=actions.index(req['method'])
        keep=7 if 'keep' not in req else 8 if req['keep'] else 12
        flags=int(req.get('paths',False))+2*int('tokens' in req)+4*int(keep!=12)
        args=f'action: {action},keep: {keep},flags: {flags},trace: {literal(encoded)},refused: {str(failed).lower()}'
        if args in known:continue
        known.add(args)
        out.append(f'\npub fn test_cli_read_{len(known)}() -> bool:\n\tfacets no_gc, fuel\n')
        out.append(f'\treturn cli_read_check({args})\n')
    (w/'read_test.lsrk').write_text(''.join(out))
