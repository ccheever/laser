import os,shutil,subprocess
from pathlib import Path

def harvest(w):
    s=(Path(os.environ['RUST_TREE'])/'apple/tool/src/build/prebuilt.rs').read_text()
    original=''
    for fn in ['status_observation','compile_clock_object']:
        a=s.index('pub(super) fn '+fn+'(')
        original+=s[a:s.index('\n}',a)+2]+'\n'
    (w/'hooks_original.rs').write_text(original)
    shutil.copy('oracle/hooks.rs',w)
    subprocess.run(['rustc','--edition=2021','hooks.rs','-o','hooks'],cwd=w,check=True)
    raw=subprocess.check_output([w/'hooks'],cwd=w,text=True)
    return ''.join(row+'\t.\n' for row in raw.splitlines())

def cases(lit):
    body=''
    for i,line in enumerate(Path("oracle/hooks.tsv").read_text().splitlines()):
        fields=line.split('\t')
        assert fields.pop()=='.'
        body+=f'\npub fn test_hooks_{i}() -> bool:\n\tfacets no_gc, fuel\n'
        if fields[0]=='observe':
            _,sim,app,path,args,sources=fields
            n=['','-D|STATUS_OBSERVATION','-D|STATUS_OBSERVATION|-D|STATUS_POST_OMITTED'].index(args)
            assert bool(n)==bool(sources)
            body+=f'\treturn at_prebuilt_observation(simulator: {sim},app: {lit(app.encode())},relative: {lit(path.encode())})=={n}\n'
        else:
            _,reuse,only,tool,words,link=fields
            assert (tool=='reuse')==(reuse=='true')
            body+='\tvar buf: FixedArray[u8,16]=fixed_new()\n'
            actual=words.split('|')
            slots=['sim','triple','sdk','checkout/apple/swift/Clock.c','checkout/apple/include','output/Clock.o']
            for j,word in enumerate(actual+['']*(14-len(actual))+[link,'']):
                n=-100-slots.index(word) if word in slots else len(word)
                body+=f'\tif at_prebuilt_clock(index: {j},reuse: {reuse},compile_only: {only},edit dst: buf.as_mut_slice())!={n}: return false\n'
                if n>0: body+=f'\tif not buf.as_slice().eq_at(0,{lit(word.encode())}): return false\n'
            body+='\treturn true\n'
    return body
