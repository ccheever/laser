"""Seeded native comparisons with the pinned crate and private build scanner."""
from pathlib import Path
import os

def generated(work, tree, abi, args, run):
    os.environ['VOCAB_ABI']=str(abi)
    raw=(tree/'contract/lower/build.rs').read_text()
    scanner=work/'scanner.rs'
    scanner.write_text(raw[raw.index('#[derive(Debug, Clone, PartialEq)]'):raw.index('/// A schema default')])
    os.environ['VOCAB_SCANNER']=str(scanner)
    results={}
    for name,options in [('scan',['rustc','--edition=2021','-O']),('generated',args)]:
        run(*options,'oracle/'+name+'.rs','-L',work,'-l','static=vocabulary','-o',work/name,log=name+'_build')
        lines=run(work/name,log=name)
        print(lines,flush=True)
        for line in lines.splitlines():
            key,value=line.split()
            results[key]=int(value)
    for key in ('scanner','word','reserved','prefix','components','color_request','detent',
                'detent_order','paint','transition','shadow','gesture','property'):
        assert results[key]>=1_000_000,key
    assert 0<results['scanner_refusals']<results['scanner']
    return results
