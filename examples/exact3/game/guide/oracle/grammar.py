"""Extra generated comparisons at the native boundary."""
from pathlib import Path as P
import os,subprocess,json,sys
name=P.cwd().name
out=P(os.environ['CARGO_TARGET_DIR'])/('port-'+name)
binding=out/'libgrammar_k.rlib'
subprocess.run(['rustc','--edition=2021','--crate-name','grammar_k','--crate-type=rlib',out/'abi'/(name+'.rs'),'-L','native='+str(out),'-l','static='+name,'-o',binding],check=True)
args=['rustc','--edition=2021','-O','oracle/grammar.rs','--extern','k='+str(binding),'-o',out/'grammar']
if name=='guide':
    dirs=set()
    for line in P(sys.argv[1]).read_text().splitlines():
        if not line.startswith('{'):continue
        row=json.loads(line)
        for f in row.get('filenames',[]):
            if f.endswith(('.rlib','.so','.dylib')):dirs.add(P(f).parent)
            if f.endswith('.rlib') and row['target']['name']=='exact_game_guide':
                args+=['--extern','exact_game_guide='+f]
    for path in sorted(dirs):args+=['-L','dependency='+str(path)]
subprocess.run(args,check=True)
subprocess.run([out/'grammar',*sys.argv[2:]],check=True)
