"""Rebuild the storage foundations in isolation before testing the join."""
import json
import hashlib
import shutil
import sys
from pathlib import Path
from driver import c, start
from snapshot import validate
from footprint import verify


def whitespace_faults(body,fixture):
    # The parent routes the attempts fixture to position_try. Also
    # exercise its two whitespace operations in the separate words unit.
    original=c.source(['words'])
    unit=c.focus(body,original,fixture)
    control=c.work/'words_control.lsrk'
    control.write_text(unit+fixture)
    ok=json.loads(c.run(c.laser,'test',control,'--json'))
    assert ok['ok'] and ok['arms']==c.arms and ok['passed']>0
    faults=[]
    for name,before,after in [
        ('audit_m3',' or c==12 or ',' or '),
        ('audit_m8','if not base_whitespace(as_u32(step)):','if not ks_space(text[p]):'),
    ]:
        assert original.count(before)==1
        path=c.work/(name+'.lsrk')
        path.write_text(unit.replace(original,original.replace(before,after))+fixture)
        faults.append(('words/'+name,path))
    c.stage['refused']+=c.writers.refuse(faults,c.run,c.laser,c.arms)


def foundations():
    start()
    c.stage["base"] = validate()
    c.stage["sweep_inputs_sha256"]=verify()
    table = c.work/'debug_data'
    c.run('rustc','--edition=2021','-O','oracle/debug_data.rs','-o',table)
    assert c.run(table).encode()==Path('debug_data.lsrk').read_bytes()
    stock = c.work/'stock'
    if stock.exists():
        shutil.rmtree(stock)
    from target import select
    select(c)
    cases = c.harvest()
    print('harvested', c.stage['vectors'],flush=True)
    # Keep the lead's order. No group code is needed by these roots.
    numeric = ["vendor/num/"+n for n in "records decimal writer lib digits text utf8".split()]
    base = "vendor/base/snapshot/007/"
    body = c.source([base+n for n in "text libm/integral radix ignore pull".split()]+numeric+
                    "types words position_try ratio style_viewport storage/basis".split())
    body += c.schema_provider()+c.source("""
        build_validate build_codec debug_data debug build_defaults build_templates
        build_storage build_sections build_dynamic build_driver generated error_names
        error error_traits build_shape build_value build_skip build_input build_host
        masks transfer blocks diff lib shared/linked/relative""".split())
    c.declared(body)
    c.stage=c.report['rung1']
    c.stage['sha256']=hashlib.sha256(body.encode()).hexdigest()
    src=c.work/'foundations.lsrk'
    src.write_text(body)
    c.verify(src,'native64')
    print('native',c.stage['native64'],flush=True)
    c.replay(body,cases)
    whitespace_faults(body,cases['attempts'])
    c.stage=c.report['wasm32']
    c.verify(src,'wasm32')
    wasm=c.work/'foundations.wasm'
    c.run(c.laser,'build',c.work/'replay.lsrk','--release','--lean','--target=wasm32','-o',wasm,'--json')
    c.stage['tests']=json.loads(c.run('node','oracle/wasm.mjs',wasm))
    assert len(c.stage['tests'])==c.report['rung2']['passed']


if __name__=='__main__':
    try:
        foundations()
    except Exception as error:
        c.report['failures'].append(str(error))
        raise
    finally:
        (c.work/'foundations.json').write_text(json.dumps(c.report,indent=2)+'\n')
