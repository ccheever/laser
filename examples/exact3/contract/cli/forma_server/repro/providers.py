"""Check the lead's named interfaces without assuming a missing function's ABI."""
import json, os, re, shutil, subprocess, tempfile
from pathlib import Path

here=Path(__file__).resolve().parent
cli=here.parents[1]
providers={'server':'forma_watch','params':'forma_params'}
results={}
for entry in providers:
    probe=here/(entry+'.lsrk')
    name=probe.stem
    provider=cli/providers[name]
    sources=sorted(provider.glob('*.lsrk'))
    symbol=re.search(r'import (\w+)',probe.read_text())[1]
    shared=cli/'shared.lsrk'
    available=any(re.search(r'^pub fn '+symbol+r'\(',p.read_text(),re.M)
                  for p in sources+[shared]+list((cli/'shared').glob('*.lsrk')))
    data=dict(symbol=symbol,group=providers[name],present=available,sources=[p.name for p in sources])
    if not available:
        with tempfile.TemporaryDirectory(dir=os.environ['CARGO_TARGET_DIR']) as tmp:
            w=Path(tmp)
            shutil.copy(probe,w)
            # The published CLI schema is the only common module when
            # a producer has no exports. Keep imports before the schema.
            code=shared.read_text()
            if sources:
                code='\n'.join(p.read_text() for p in sources)+'\n'+code
                shutil.copy(here.parent/'vendor/base/text.lsrk',w)
            (w/'provider.lsrk').write_text(code)
            result=subprocess.run([os.environ['LASER'],'verify',probe.name,'--lean'],cwd=w,text=True,
                                  stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
            output=result.stdout.replace(tmp,'$WORK')
            data.update(exit=result.returncode,output=output[:1000])
            assert result.returncode and 'LSR0203' in output and symbol in output,output
    results[name]=data
    print(name,available,data.get('output','')[:340])
(here/'providers.json').write_text(json.dumps(dict(pin=os.environ['K_PIN'],probes=results),indent=2)+'\n')
