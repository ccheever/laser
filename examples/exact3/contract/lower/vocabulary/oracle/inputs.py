"""Seeded native comparisons with the pinned crate and private build scanner."""
from pathlib import Path
import os

def generated(work, tree, abi, args, run):
    os.environ['VOCAB_ABI']=str(abi)
    raw=(tree/'contract/lower/build.rs').read_text()
    scanner=work/'scanner.rs'
    scanner.write_text(raw[raw.index('#[derive(Debug, Clone, PartialEq)]'):raw.index('/// A schema default')])
    os.environ['VOCAB_SCANNER']=str(scanner)
    hosts=(tree/'contract/lower/src/style_hosts.rs').read_text()
    predicates=work/'host_predicates.rs'
    predicates.write_text(hosts[hosts.index('fn column('):hosts.index('/// The rows an attribute writes')])
    os.environ['VOCAB_HOSTS']=str(predicates)
    results={}
    for name,options in [('scan',['rustc','--edition=2021','-O']),('generated',args),('host_cases',args),('job_cases',['rustc','--edition=2021','-O'])]:
        run(*options,'oracle/'+name+'.rs','-L',work,'-l','static=vocabulary','-o',work/name,log=name+'_build')
        options=['1000000'] if name in ('job_cases','host_cases') else []
        lines=run(work/name,*options,log=name)
        print(lines,flush=True)
        for line in lines.splitlines():
            key,value=line.split()
            results[key]=int(value)
    for key in ('host_columns','host_sets','dataset_numbers','scanner','word','reserved','prefix','components','color_request','detent',
                'detent_order','paint','transition','shadow','gesture','property'):
        assert results[key]>=1_000_000,key
    assert 0<results['scanner_refusals']<results['scanner']
    return results
