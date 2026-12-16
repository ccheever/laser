"""Replay the private preview display loop with captured stream boundaries."""
from pathlib import Path
import json
from verify_vectors import literal

def generate(g):
    w=g.work
    src=(g.rust/'contract/cli/src/main.rs').read_text()
    start=src.index('for p in val["previews"]')
    end=src.index('            }\n            if verify &&',start)
    check=src[end:].split('if verify && ',1)[1].split(' {',1)[0]
    code='''
fn main(){
    for line in std::io::stdin().lines() {
        let val:serde_json::Value=serde_json::from_str(&line.unwrap()).unwrap();
        let mut rows:Vec<(u8,String)>=Vec::new();
        macro_rules! println { ($($arg:tt)*) => { rows.push((1,format!("{}\\n",format_args!($($arg)*)))) } }
        macro_rules! eprintln { ($($arg:tt)*) => { rows.push((2,format!("{}\\n",format_args!($($arg)*)))) } }
        LOOP
        let code=u8::from(REFUSAL);
        std::println!("{}",serde_json::json!([code,rows]));
    }
}
'''.replace('LOOP',src[start:end]).replace('REFUSAL',check)
    (w/'preview.rs').write_text(code)
    args=(w/'dev.args').read_text().splitlines()
    args[2]='preview.rs'
    args[4]='preview-ref'
    (w/'preview.args').write_text('\n'.join(args)+'\n')
    g.run(2,'compile_preview',['rustc','@preview.args'])
    docs=[None,True,{},[],{'ok':1},{'ok':True},{'ok':'true','previews':{}},{'previews':[]},
          {'previews':[None,{},False,{'status':False,'name':13,'node_count':'3'}]},
          {'ok':False,'previews':[{'status':'ok','name':'x','diagnostics':True}]},
          {'ok':True,'previews':[{'name':'one','status':'ok','node_count':8},
           {'name':'日','diagnostics':[{},None,{'id':'id','message':'line\n\x00two'}]}, {'name':'three'}]}]
    docs.extend([dict(ok=True,previews=[dict(before=before,node_count=456,
                diagnostics=[dict(id='x',message='last')])]) for before in [[],{},[1,2],{'extra':False}]])
    for v in [0,1,-1,1.3,1<<32,(1<<64)-1,None,[],{},'0']:
        docs.append(dict(ok=True,previews=[dict(status='error',name='β',node_count=v,
                  diagnostics=[dict(id='diag',message='problem')])]))
    samples=[json.dumps(d,ensure_ascii=False) for d in docs]
    (w/'preview.bin').write_text('\n'.join(samples)+'\n')
    from prepare import observe
    lines=observe('preview','preview.bin').splitlines()
    tests=[Path(__file__).with_name('preview.in').read_text()]
    for s,line in zip(samples,lines,strict=True):
        code,rows=json.loads(line)
        expected=bytearray()
        records=bytearray()
        for stream,row in rows:
            expected.extend(row.encode())
            records.append(stream)
            records.extend(len(expected).to_bytes(2,'little'))
        tests.append(f'pub fn test_cli_preview_{len(tests)}() -> bool:\n\treturn cli_preview_check(s: {literal(s.encode())},expected: {literal(bytes(expected))},records: {literal(bytes(records))},code: {code})\n')
    (w/'preview_test.lsrk').write_text('\n'.join(tests))
