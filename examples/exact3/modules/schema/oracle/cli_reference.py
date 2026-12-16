"""Build inspection and native receipt answers with the pinned Rust types."""
import json,os,shutil,subprocess,tempfile
from pathlib import Path

def cases():
    vectors=[json.loads(s) for s in Path('oracle/vectors.jsonl').read_bytes().splitlines()]
    docs=list(dict.fromkeys(a for j,s,ok,a in vectors if j=='release_for' and ok))
    assert docs
    for doc in docs:
        yield ['release',doc]
    r=json.loads(next(doc for doc in docs if '"view_commands"' in doc))
    e=r['surface']['entries'][-1]
    r['surface']['entries']=[e,dict(e,view_commands=['β','z']),dict(e,view_commands=['a']),e]
    r['protocol_routes']={'z':'/last','a':'/first'}
    r['swift_pins']={'y':'x','a':'b'}
    r['grants']=[dict(kind='url-origin',capability='https',arg='a"b'),
                 dict(kind='capability',name='notify'),dict(kind='path-prefix',capability='fs',arg='/tmp\n'),
                 dict(kind='capability',name='notify')]
    raw=json.dumps(r,ensure_ascii=False)
    yield ['release',raw]
    for bad in [dict(r,unexpected=1),dict(r,grants=None),dict(r,implementations={'a':None}),
                dict(r,target='bad'),dict(r,surface=dict(r['surface'],entries=[None])),
                dict(r,grants=[dict(kind='path-prefix',arg='x')]),
                dict(r,surface=dict(r['surface'],entries=[dict(e,view_commands=[None])]))]:
        yield ['release',json.dumps(bad)]
    for other in [raw[:-1],raw+' 0','{}','null','[]','{"target":"ios",'+raw[1:],
                  raw.replace('"surface": {','"surface": {"artifact_id":"dup",'),
                  raw.replace('"z": "/last"','"z":"old","z": "/last"')]:
        yield ['release',other]
    for s in ['{}','{"app":{}}','', '{', '[1,]', '{"a":1}\n!', '{"雪":\n bad}', '{"a":"\\uD800"}',
              '{"app":{"id": "shop"}}', '["a"\n','[1e400]', '['*129+']'*129]:
        yield ['manifest',s]

def reference(scratch):
    rust=Path(os.environ.get('RUST_TREE') or os.environ['EXACT3_BASE']).resolve()
    inputs=list(cases())
    with tempfile.TemporaryDirectory(dir=scratch) as tmp:
        tree=Path(tmp)/'tree'
        shutil.copytree(rust,tree,symlinks=True,ignore=shutil.ignore_patterns('.git','target'))
        examples=tree/'modules/schema/examples'
        examples.mkdir(exist_ok=True)
        shutil.copyfile('oracle/adapter/rows.rs',examples/'rows.inc')
        shutil.copyfile('oracle/cli_fixture.rs',examples/'cli_fixture.rs')
        data=''.join(json.dumps(x)+'\n' for x in inputs)
        answers=subprocess.check_output(['cargo','run','-q','--offline','--locked',
            '-p','exact-module-schema','--example','cli_fixture'],cwd=tree,input=data.encode())
    return b''.join((json.dumps([*row,json.loads(line)],separators=(',',':'))+'\n').encode()
                    for row,line in zip(inputs,answers.splitlines(),strict=True))

if __name__=='__main__':
    p=Path(os.environ['SCHEMA_SCRATCH'])
    (p/'cli-fixtures.jsonl').write_bytes(reference(p))
