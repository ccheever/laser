"""Native replay for kmutate. No Rust tree, generated goldens or mutable inputs."""
from pathlib import Path
import gzip
import json
import os
import re
import shlex
import subprocess
import sys
import tempfile

src=Path(__file__).resolve().parents[1]
lead=['../types','../entry','../vendor/base/text','../reader','../writer','../debug','../pool']
vectors={'page':'pages','names':'names','codec':'codecs','utf':'codecs','texts':'texts',
         'holds':'holds','variants':'variants','shape':'shapes','display':'displays',
         'traits':'traits','items':'items','equality':'equalities'}
order=(src/'order').read_text().split()
owned='\n'.join((src/p).read_text() for p in order if not p.startswith('num_'))
names=re.findall(r'(?m)^(?:pub )?fn (plan_\w+)\(',owned)
parts=[src/(p+'.lsrk') for p in lead]+[src/p for p in order]+sorted((src/'oracle').glob('*.lsrk'))
parts.append(src/'oracle/adapter/owner.lsrk')
source='\n'.join(p.read_text() for p in parts)
tests=re.findall(r'(?m)^pub fn (test_plan_\w+)\(\)',source)

def run(*argv):
    result=subprocess.run(argv,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    if result.returncode:
        print(result.stdout[-1500:],file=sys.stderr)
        sys.exit(1)
    return result.stdout

def replay():
    Path('replay.lsrk').write_text(source)
    run(os.environ['LASER'],'build','replay.lsrk','--dev','--lean','--owner','PlanValuesStore','--emit-abi','abi')
    c=Path('abi/replay.c').read_text()
    main=['int main(void) { bool ok=false;']
    # Exercise the real session and its arena budgets. The ABI prefix is
    # compiler generated. Method order is compare, held, publish.
    host=re.search(r'size_t (laser_host_\w+_PlanValuesStore_\w+)_size\(',c).group(1)
    main.append("""
        HOST_State *store=calloc(1,HOST_size(1));
        if (!store) return 2;
        HOST_begin(store,1);
        if (HOST_create(store,0)) return 3;
        uint8_t view[32]={0};
        uint8_t input[]="two persistent shared strings";
        LaserSliceU8 text={input,sizeof input-1};
        LaserMutSliceU8 buf={view,sizeof view};
        uint64_t left=0,right=0,held=0;
        int32_t cmp=1;
        if (HOST_method2(store,0,false,text,buf,&left) || left==UINT64_MAX ||
            HOST_method2(store,0,false,text,buf,&right) || right==UINT64_MAX ||
            !left || left==right || memcmp(input,view,text.len) ||
            HOST_method0(store,0,false,left,right,&cmp) || cmp ||
            HOST_method1(store,0,false,left,1,&held) || held!=1 ||
            HOST_method1(store,0,false,right,1,&held) || held!=1 ||
            HOST_destroy(store,0)) return 4;
        free(store);
    """.replace("HOST_",host+"_"))
    for i,(name,fn) in enumerate(vectors.items()):
        b=gzip.decompress((src/'oracle'/(name+'.bin.gz')).read_bytes())
        Path(name+'.bin').write_bytes(b)
        main.append(f'''{{
            FILE *f=fopen("{name}.bin","rb");
            static uint8_t data[{len(b)}];
            if (!f || fread(data,1,sizeof data,f)!=sizeof data) return 2;
            fclose(f);
            if (laser_plan_values_{fn}((LaserSliceU8){{data,sizeof data}},&ok) || !ok) {{
                fprintf(stderr,"failed {name}\\n"); return 1;
            }}
        }}''')
    for test in tests:
        main.append(f'if (laser_{test}(&ok) || !ok) {{ fprintf(stderr,"failed {test}\\n"); return 1; }}')
    if '--trace' in sys.argv:
        # Coverage counts use only the original generated function bodies.
        for i,name in enumerate(names):
            c,n=re.subn(r'(?m)^((?:static )?uint32_t laser_'+name+r'\([^\n]*\) \{)',r'\1 hits['+str(i)+']++;',c)
            assert n==1,(name,n)
            main.append(f'printf("{name} %llu\\n",hits[{i}]);')
        c=f'static unsigned long long hits[{len(names)}];\n'+c
    else:
        # A mutant can stop advancing a cursor. Bound visits to each loop
        # across this fixed corpus. Leave wall-clock timeouts to kmutate.
        guard = (' static unsigned long visits; if (++visits > 1000000UL) '
                 '{ fprintf(stderr, "loop limit in %s at %d\\n", __func__, __LINE__); exit(1); }')
        c, loops = re.subn(r'(?m)^ +while \(1\) \{', lambda m: m[0]+guard, c)
        assert loops > 0
    main.append('return 0; }')
    Path('run.c').write_text('#include <stdio.h>\n#include <stdlib.h>\n#include <string.h>\n'+c+'\n'+'\n'.join(main))
    run(*shlex.split(os.environ.get('CC','cc')),'-std=c11','-O0','-ffp-contract=off','-Iabi','run.c','-lm','-o','runner')
    hits=run('./runner')
    if '--trace' in sys.argv:
        counts={k:int(v) for k,v in (row.split() for row in hits.splitlines())}
        print(json.dumps(dict(calls=counts,unreached=[k for k,n in counts.items() if not n]),indent=2))
    else:
        print('passed',len(vectors),'vector sets and',len(tests),'K controls')

with tempfile.TemporaryDirectory(dir=os.environ['TMPDIR'],prefix='replay.') as wd:
    os.chdir(wd)
    replay()
