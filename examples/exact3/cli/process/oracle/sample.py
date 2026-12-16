"""Build only the reachable K definitions during a single-source fault sweep."""
from pathlib import Path
import json,os,re,shutil,subprocess,sys,tempfile
sys.path.insert(0,'oracle')
import join

with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR']) as tmp:
    w=Path(tmp)
    join.stitch(w,[r for r in join.groups() if r['group'] in ('manual','parse','catalog','fix','process')])
    source=(w/'joined.lsrk').read_text()
    if os.environ.get('KMUTATE_ROOT'):
        for path in (Path('process/diagnostic.lsrk'),Path('process/fields.lsrk'),Path('process/render.lsrk'),Path('process/panic.lsrk'),Path('process/stream.lsrk'),Path('process/envelope.lsrk'),Path('process/arguments.lsrk'),Path('process/finish.lsrk'),Path('process/invoke.lsrk')):
            altered=Path(os.environ['KMUTATE_ROOT']).resolve()/path
            if not altered.exists():continue
            original=path.read_text().rstrip()
            assert source.count(original)==1
            source=source.replace(original,altered.read_text().rstrip())
    source+="\n"+Path("process/oracle/probes.lsrk").read_text()
    matches=list(re.finditer(r'^(?:@export_abi\n)?(?:pub )?(?:fn|const|record|sum|owner) (\w+)',source,re.M))
    defs={m[1]:source[m.start():matches[i+1].start() if i+1<len(matches) else len(source)]
          for i,m in enumerate(matches)}
    queue={'xcli_receipt_input','xcli_finish','xcli_invoke','xcli_os_args','xp_private_checks','xcli_emit','xcli_emit_detail','xcli_process_json','xr_private_checks','xcli_dev_diagnostic','xcli_render','xcli_render_field','xcli_public_location','xcli_process_record'}
    used=set()
    while queue:
        key=queue.pop()
        used.add(key)
        queue|=(set(re.findall(r'\w+',defs[key]))&defs.keys())-used
    body='\n'.join(s for name,s in defs.items() if name in used)
    active=set(re.findall(r'\w+',body))
    for name,symbols in re.findall(r'^from "(.*?)" import (.+)',source,re.M):
        names=[s for s in symbols.split(', ') if s in active]
        if names:body='from "'+name+'" import '+', '.join(names)+'\n'+body
    (w/'manual.lsrk').write_text(body+'\n')
    oracle=Path('process/oracle')
    shutil.copy(oracle/'render.bin',w)
    shutil.copy(oracle/'panic.json',w)
    shutil.copy(oracle/'pretty.bin',w)
    shutil.copy(oracle/'arguments.bin',w)
    shutil.copy(oracle/'projection.bin',w)
    shutil.copy(oracle/'wasm.mjs',w)
    args=[os.environ['LASER'],'build','manual.lsrk','--release','--lean','--target=wasm32','--json',
          '--wasm-export','laser_xcli_receipt_input','--wasm-export','laser_xcli_finish','--wasm-export','laser_xcli_invoke',
          '--wasm-export','laser_xcli_os_args','--wasm-export','laser_xcli_emit','--wasm-export','laser_xcli_process_json','--wasm-export','laser_xcli_emit_detail',
          '--wasm-export','laser_xp_private_checks','--wasm-export','laser_xr_private_checks','--wasm-export','laser_xcli_dev_diagnostic','--wasm-export','laser_xcli_render','--wasm-export','laser_xcli_render_field',
          '--wasm-export','laser_xcli_public_location','--wasm-export','laser_xcli_process_record']
    info=json.loads(subprocess.run(args,cwd=w,stdout=subprocess.PIPE).stdout)
    assert info['ok'] and info['verification_mode']=='lean4',info
    subprocess.run(['node','wasm.mjs','sample'],cwd=w,check=True,timeout=15)
