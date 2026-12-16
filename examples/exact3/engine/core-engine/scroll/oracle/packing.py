"""Both allocation tests use Producer directly, outside the engine."""
import json
from pathlib import Path
import subprocess
import harness as h
import cases
import replay_cases as turns
import replay

NAMES = ['packing_a_window_allocates_for_arenas_instead_of_each_child_list_and_string',
         'packing_a_list_change_adds_only_arena_storage_to_the_cost_of_applying_it']


def capture(config):
    tests=h.package/'tests'
    text=(h.rust/tests/'scroll_allocation.rs').read_text()
    for expected,record in [
        ('assert_eq!(Tables::of(&whole).unwrap(), before);',
         'record_pack(&before,&whole,clone_children as u32 + 2 * clone_text as u32,made,0);'),
        ('assert_eq!(consumer.tables(), expected);','record_pack(&expected,&delta,3,published,applied);')]:
        assert text.count(expected)==1
        text=text.replace(expected,expected+'\n        '+record)
    (h.tree/tests/'ce_packing.rs').write_text(text+Path('oracle/packing.rs').read_text())
    cmd=['cargo','test','--offline','--locked','-p','exact-core-engine','--features','development',
         '--test','ce_packing','packing_a_','--','--test-threads=1']
    raw=h.work/(config+'-packing.jsonl')
    raw.unlink(missing_ok=True)
    env=dict(h.env,RUSTFLAGS=' '.join('--cfg '+f for f in cases.configs[config]),CE_PACK_LOG=str(raw))
    log=h.work/(config+'-packing.log')
    with log.open('w') as stream:
        result=subprocess.run(cmd,cwd=h.tree,env=env,stdout=stream,stderr=subprocess.STDOUT)
    assert result.returncode==0,log.read_text()[-1600:]
    passed=h.verify(' '.join(cmd),log.read_text(),NAMES if config!='portable' else NAMES[:1])
    rows=sorted(map(json.loads,raw.read_text().splitlines()),key=lambda r:(r[0],len(r[5])))
    assert [r[0] for r in rows]==[0,0,1,2]+([3] if config!='portable' else [])
    passed['allocations']=[r[1:3] for r in rows]
    return rows,passed


def generate(rows):
    import struct
    source=Path('oracle/pack.lsrk').read_text()
    def words(items):
        return b''.join(struct.pack('<I',v) for v in items)
    def literal(data):
        return 'b"'+''.join('\\x%02x'%i for i in data)+'"'
    for i,record in enumerate(rows):
        tag,made,applied,head,roots,nodes,texts,packed,links,labels,utf8=record
        if tag==0 and len(nodes)==257:
            base=made
        bounded=made<=applied+32 if tag==3 else made<=base+8
        data=words([len(roots),len(nodes),len(texts),*roots])
        data+=b''.join(words([key,gen,len(children),*children]) for key,gen,children in nodes)
        data+=b''.join(words([key,len(s.encode())])+s.encode() for key,s in texts)
        expected=struct.pack('<QIQQII',*head)+words([len(packed),len(labels)])
        expected+=b''.join(map(words,packed+labels))+words([len(links),*links])+bytes(utf8)
        source+=f'\n@export_abi\nfn test_ce_pack_{i}() -> bool:\n'
        source+=f'\treturn ce_pack_window(tag:{tag},bounded:{str(bounded).lower()},tables:{literal(data)},revision:{literal(expected)})\n'
    return source


def vector(rows):
    # Compare allocation laws rather than host allocator constants. Store
    # repeated tables only once, including all three clone control inputs.
    tables={}
    steps=[]
    for tag,made,applied,*values in rows:
        if tag==0 and len(values[2])==257:
            base=made
        bounded=made<=applied+32 if tag==3 else made<=base+8
        encoded=json.dumps(values,separators=(',',':'))
        steps.append([tag,bounded,tables.setdefault(encoded,len(tables))])
    return json.dumps(steps)+'\n'+''.join(line+'\n' for line in tables)


def verify(rows):
    types=Path('../vendor/scene/types.lsrk').read_text()
    producer=Path('vendor/scene/producer.lsrk').read_text()
    src=types+'\n'+producer[:producer.index('@export_abi\nfn scene_producer_trace')]
    probes=generate(rows)
    mutant=src.replace('p.revision+=1','p.revision+=2')
    return replay.verify(h.work,'packing',src,probes,len(rows),mutant,'advance revision twice')
