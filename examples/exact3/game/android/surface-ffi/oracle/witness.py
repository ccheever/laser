# Observe successful returns at the generated ABI. Keep file operations
# off the audio callback by draining the atomic flags at process exit.
def witness_build():
    path=work/'native/port.c'
    c=path.read_text()
    names=re.findall(r'^uint32_t laser_((?:gb|ct|ns|as)_\w+)\([^\n]*\) \{',c,re.M)
    assert names
    header='#include <stdio.h>\n#include <stdlib.h>\n#include <stdatomic.h>\n'
    header+='static _Atomic unsigned int called['+str(len(names))+'];\n'
    footer='\n__attribute__((destructor)) static void save_calls(void){\n'
    footer+='const char *p=getenv("PORT_WITNESS"); if(!p)return; FILE *f=fopen(p,"a");if(!f)abort();\n'
    for i,name in enumerate(names):
        start=c.index('uint32_t laser_'+name+'(',c.index('uint32_t laser_'+name+'(')+1)
        end=c.index('\n}',start)
        body=c[start:end]
        assert 'return LASER_OK;' in body,name
        body=body.replace('return LASER_OK;',f'{{atomic_fetch_add_explicit(&called[{i}],1,memory_order_relaxed);return LASER_OK;}}')
        c=c[:start]+body+c[end:]
        footer+=f'if(atomic_load(&called[{i}]))fprintf(f,"{name} %u\\n",atomic_load(&called[{i}]));\n'
    path.write_text(header+c+footer+'fclose(f);}\n')

def observe():
    path=work/'observed'
    path.unlink(missing_ok=True)
    env['PORT_WITNESS']=str(path)

def require_calls(required):
    counts={name:int(count) for name,count in (line.split() for line in Path(env.pop('PORT_WITNESS')).read_text().splitlines())}
    e['call_counts']=counts
    seen=set(counts)
    missing=set(required.split())-seen
    assert not missing, f'No successful K return for {sorted(missing)}'
    e['adapter_calls']=sorted(seen)
