"""Instrument the server at its provider, stale check and commit boundaries."""
import json,shutil,itertools
import group_runner as g
from traces import canonical
from wire import literal

def generate(seen):
    w=g.work
    src=(g.rust/'contract/cli/src/forma_serve.rs').read_text()
    reply=src[src.index('    fn commit_reply('):src.index('    /// The writer a write')]
    body=src[src.index('    fn transaction('):src.index('    /// Plan over')]
    for _ in range(2):
        a=body.index('        let stale: Vec<&String>')
        b=body.index('        }\n',body.index('        if !stale.is_empty()',a))
        body=body[:a]+'        step(14)?;\n'+body[b+10:]
    body=body.replace('false => self.app_params(),','false => {step(10)?;self.app_params()},')
    body=body.replace('let issued = self.issued.get','step(7)?;let issued = self.issued.get')
    body=body.replace('self.issued.remove(&id);','step(25)?;self.issued.remove(&id);')
    run=src[src.index('    fn run(\n'):src.index('        // The design\'s files are the crate')]
    run+='''
        let (unknown,n)=CALLS.with(|p|(p.borrow().unknown,p.borrow().files));
        stage(16,i32::from(!unknown))?;
        step(17)?;
        step(18)?;
        let planned=Planned{files:(0..n).map(|i|(format!("p{i}"),"text".into(),vec![])).collect()};
        stage(19,i32::from(n))?;
'''+src[src.index('        if !undo {\n            self.write_checks'):src.index('        let mut out = json!({\n            "files": files_json(snap)')].replace('self.write_checks(&texts, &planned, &self.last_key.clone())?', 'step(20)?')
    run+='''        step(21)?;
        let mut out=json!({});
'''+src[src.index('        if with_texts {'):src.index('            let path = self.dir.join(file);',src.index('        if with_texts {'))]+'''
            step(22)?;
        }
        step(23)?;
        step(24)?;
        out["inverse"]=json!("new");
        Ok(out)
    }
'''
    (w/'transaction_body.rs').write_text('impl Server{\n'+reply+body+run+'}\n')
    shutil.copyfile(g.oracle/'transaction.rs',w/'transaction.rs')
    g.rustc('transaction','transaction-ref',deps=('serde_json',))
    rows=[(kind,n,single,0,unknown,texts,restore) for kind,n,single,unknown,texts,restore in itertools.product(range(3),range(3),[True,False],[True,False],[True,False],[True,False])]
    for k in range(3):
        for fault in [1,2,3,4,5,6,7,8,11,12,13,14,15,17,18,19,20,21,22,23,24]:
            rows.append((k,1,True,fault,False,True,False))
    (w/'transaction.ndjson').write_text(''.join(canonical(r)+'\n' for r in rows))
    lines=g.run(2,'reference_transaction',['./transaction-ref']).splitlines()
    out=[(g.oracle/'transaction.in').read_text()]
    for i,((kind,_,single,_,_,texts,restore),line) in enumerate(zip(rows,lines,strict=True)):
        trace,failure=json.loads(line)
        encoded=bytes(v for op,r in trace for v in [op,r+1])
        out.append(f'\npub fn test_cli_transaction_{i}() -> bool:\n\tfacets no_gc, fuel\n')
        args=f'kind: {kind},single: {single},texts: {texts},restore: {restore}'.lower()
        out.append(f'\treturn cli_transaction_check({args},trace: {literal(encoded)},failure: {failure})\n')
    (w/'transaction_test.lsrk').write_text(''.join(out))
