"""Rebuild the observation set and replay each input through K."""
from pathlib import Path
import shutil
import sys

sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'oracle'))
import group_runner as g
import capture
import vectors
import boundary
import controls

cli=g.repo.parent
base=cli/'vendor/base'
w=g.work

def syntax(oracle=g.oracle):
    # Same dependency order and private joins as contract/syntax.
    lex=cli/'vendor/contract/syntax/lex'
    components=[base/(k+'.lsrk') for k in ('fields','text','radix','number')]
    components.append(lex.parent/'shared.lsrk')
    components.extend(lex/name for name in (oracle/'syntax/sources.txt').read_text().splitlines())
    body=[]
    for p in components:
        s=p.read_text()
        if p.name=='fields.lsrk': s=s.replace('pub record ','record ')
        if p.name=='number.lsrk':
            line,s=s.split('\n',1)
            assert line=='from "fields.lsrk" import base_Decimal, base_Width'
        body.append(s.expandtabs(2).rstrip()+'\n')
    (w/'syntax.lsrk').write_text(''.join(body))
    build=[g.laser,'build','syntax.lsrk','--release','--lean']
    g.run(1,'lexer_native',build+['--emit-abi','abi','--static-lib','libsyntax.a'])
    g.run(1,'lexer_wasm',build+['--target=wasm32','--wasm-export','laser_cs_lex',
          '--wasm-export','laser_cs_scan_raw','--wasm-export','laser_cs_known_unit_static',
          '-o','syntax.wasm'])

def main():
    syntax()
    capture.prepare()
    observed=capture.collect()
    vectors.emit_vectors(w,g.oracle)
    if (w/'observed.tsv').read_bytes()!=(g.oracle/'observed.tsv').read_bytes():
        raise RuntimeError('reference case, exit status, count or vector drift in observed.tsv')
    detail=g.evidence['reference_failures']['llp1248_wave1_bit_identical_plans_across_flagship_apps']
    assert 'apps/shop/modules/item-code/module.contract' in detail and 'syntax-expected-declaration' in detail
    probes=[r for r in observed if r[1].startswith('probe_')]
    count=sum(r[3] for r in observed)
    g.evidence['cases']=dict(original=len(observed)-len(probes),independent=len(probes),
                             total_calls=count,independent_calls=sum(r[3] for r in probes))
    native=g.run(2,'native_abi',['./compare'])
    assert f'{count} native vectors matched' in native
    g.evidence['native_vectors']=native.strip()
    wasm=g.run(2,'wasm_abi',['node','scan.js','syntax.wasm'])
    assert f'{count} Wasm scans matched' in wasm
    g.evidence['wasm_vectors']=wasm.strip()
    for p in ['records.lsrk','plan.lsrk']:
        shutil.copyfile(cli/'vendor/plan/shared'/p,w/p)
    g.run(2,'tokens',[g.laser,'test','tokens_test.lsrk'])
    g.run(2,'deep',[g.laser,'test','deep_test.lsrk','--pilot-fuel','2000000000'])
    g.run(2,'round',[g.laser,'test','round_test.lsrk'])
    boundary.generate(cli,w,g.oracle)
    g.run(2,'baked',[g.laser,'test','baked_test.lsrk'])
    # Both standalone test units include the same private codec driver.
    # Link just the generated entries against one common driver in wasm.
    helper=(g.oracle/'round.in').read_text()
    baked=(w/'baked_test.lsrk').read_text()
    assert baked.startswith(helper)
    (w/'baked_entries_test.lsrk').write_text(baked[len(helper):])
    g.wasm_replay('round_wasm',('round','baked_entries'))
    for m in ['boundary','envelope']:
        g.run(2,m,[g.laser,'test',m+'_test.lsrk'])
    g.wasm_replay('boundary_wasm',('boundary',))
    collection_wasm()
    controls.run()


def collection_wasm(count=4,oracle=g.oracle):
    # Keep the freestanding target closed over its imports. Bind just
    # the overlap-safe byte move clang introduced during optimization.
    g.run(1,'move',['clang-18','--target=wasm32','-O2','-ffreestanding','-fno-builtin',
                     '-c',oracle/'move.c','-o','move.o'])
    names=[line.split('(')[0].split()[-1] for line in (w/'envelope_test.lsrk').read_text().splitlines()
           if line.startswith('pub fn test_cli_envelope_')]
    assert len(names)==count
    args=[x for name in names for x in ('--wasm-export','laser_'+name)]
    g.run(1,'build_collection',[g.laser,'build','envelope_test.lsrk','--target=wasm32',
          '--release','--lean','--wasm-ld-arg=move.o','--wasm-ld-arg=-zstack-size=262144',
          *args,'-o','collection.wasm'])
    output=g.run(2,'collection_wasm',['node',cli/'shared/oracle/wasm.js','collection.wasm',*names])
    assert output.splitlines()==names
    g.evidence['rungs']['2'][-1].update(passed=len(names),tests=len(names),target='wasm32')


if __name__=='__main__':
    g.finish(main)
