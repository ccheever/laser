#!/usr/bin/env python3
"""Read samply stacks; use atos' exact-PC DWARF inlines, not sidecar start lines."""
import collections, gzip, json, re, subprocess, sys
from pathlib import Path
ROOT = Path('/Users/ccheever/projects/laser-lanes/_src/exact2')
OUT = Path(__file__).resolve().parent / 'profiles'
TARGET = ROOT.parent / 'exact2-target/release'
NAMES = {'markdown-corpus':'corpus','markdown-dense':'dense','caltrain':'caltrain','scaling':'scaling','flow':'flow','canvas':'canvas'}
PREFIX = str(ROOT) + '/'

def short(file):
    return file.removeprefix(PREFIX)

def category(name, file):
    if file.startswith(PREFIX) and not short(file).startswith('vendor/'):
        if '/examples/census' in file or file.endswith('/census_metrics.rs'):
            return 'driver'
        return 'first-party'
    if 'libsystem_malloc' in file:
        return 'allocator'
    if file.startswith(str(TARGET)) and ('0x' in name or name=='UNKNOWN'):
        return 'unresolved application code'
    if any(x in name.lower() for x in ['malloc','free','realloc','alloc::alloc::','raw_vec','__rust_alloc','__rust_dealloc','__rdl_alloc','__rdl_dealloc']):
        return 'allocator'
    return 'dependency/system'

def read_profile(name):
    stem = ROOT / ('census-' + NAMES[name] + '.json')
    raw = OUT/(name+'.json.gz')
    p = json.load(gzip.open(raw if raw.exists() else str(stem)+'.gz'))
    if '--cached' in sys.argv:
        saved=json.load(gzip.open(OUT/(name+'.frames.json.gz')))
        ts=[t for t in p['threads'] if t['samples']['length']]
        for item in saved:
            for fs in item['frames']:
                for f in fs:
                    if f[0].startswith('0x') and f[1]: f[0]=Path(f[1]).name+'!'+f[0]
        return p,list(zip(ts,[x['frames'] for x in saved]))
    syms = json.load(open(str(stem)+'.syms.json'))
    strings = syms['string_table']
    symbol_maps = {d['debug_name']: (dict(d['known_addresses']),d['symbol_table']) for d in syms['data']}
    threads = []
    for t in p['threads']:
        # No worker threads in these synchronous drivers; explicitly retain all sampled threads.
        if not t['samples']['length']: continue
        frames=[]
        for i in range(t['frameTable']['length']):
            fn=t['frameTable']['func'][i]; resource=t['funcTable']['resource'][fn]
            lib=p['libs'][t['resourceTable']['lib'][resource]] if resource is not None and resource>=0 else {}
            addr=t['frameTable']['address'][i]
            known, table=symbol_maps.get(lib.get('debugName'),({},[]))
            entry=table[known[addr]] if addr in known and known[addr] is not None else {}
            symbol=strings[entry['symbol']] if 'symbol' in entry else t['stringArray'][t['funcTable']['name'][fn]]
            if symbol.startswith('0x'): symbol=lib.get('debugName','unknown')+'!'+symbol
            frames.append([(symbol,lib.get('path',''),0)])
        binary='census' if name.startswith('markdown-') else ('census_canvas' if name=='canvas' else 'census_metrics')
        relevant=[]
        for i in range(t['frameTable']['length']):
            fn=t['frameTable']['func'][i]; resource=t['funcTable']['resource'][fn]
            if resource is not None and resource>=0:
                lib=p['libs'][t['resourceTable']['lib'][resource]]
                if lib['debugName']==binary: relevant.append((i,t['frameTable']['address'][i]))
        dsym=TARGET / ('examples/'+binary+'.dSYM' if binary.startswith('census') and binary!='census_metrics' else 'census_metrics.dSYM')
        for start in range(0,len(relevant),200):
            batch=relevant[start:start+200]
            raw=subprocess.check_output(['xcrun','atos','-o',str(dsym),'--offset','-fullPath','-inlineFrames','-d','<<<PC>>>',*[hex(a) for i,a in batch]],text=True)
            raw=subprocess.check_output(['rustfilt'],input=raw,text=True)
            chunks=raw.split('<<<PC>>>')
            chunks=[c.strip() for c in chunks]
            if len(chunks)==len(batch)+1 and not chunks[-1]: chunks.pop()
            if len(chunks)!=len(batch): raise ValueError((len(chunks),len(batch),raw[:400]))
            for (i,addr), chunk in zip(batch,chunks):
                resolved=[]
                for line in chunk.splitlines():
                    m=re.match(r'^(.*?) \(in .*?\)(?: \((.*):(\d+)\))?$',line)
                    if m: resolved.append((m[1],m[2] or '',int(m[3] or 0)))
                    else: resolved.append((line,'',0))
                if resolved: frames[i]=resolved
        threads.append((t,frames))
    return p, threads

def samples(threads):
    for t,frames in threads:
        stacks=t['stackTable']; cache={}
        for stack,cpu in zip(t['samples']['stack'],t['samples']['threadCPUDelta']):
            if stack is None or cpu is None or cpu<=0: continue
            if stack not in cache:
                physical=[]; s=stack
                while s is not None:
                    physical.append(frames[stacks['frame'][s]])
                    s=stacks['prefix'][s]
                cache[stack]=physical
            yield cpu,cache[stack]

def summarize(name):
    p,threads=read_profile(name)
    # Keep exact symbolication independent of the dSYM for later inspection.
    if '--cached' not in sys.argv:
        with gzip.open(OUT/(name+'.frames.json.gz'),'wt') as f:
            json.dump([{'frames':frames} for t,frames in threads],f,separators=(',',':'))
    self_time=collections.Counter(); inclusive=collections.Counter(); direct=collections.Counter(); locations=collections.Counter(); cats=collections.Counter()
    total=0; count=0
    for cpu,physical in samples(threads):
        count+=1; total+=cpu
        inner=physical[0][0]; self_time[inner[0]]+=cpu; cats[category(*inner[:2])]+=cpu
        seen=set()
        for fs in physical:
            for fn,file,line in fs:
                seen.add(fn)
        for fn in seen: inclusive[fn]+=cpu
        # Product source attribution for an inlined std operation: nearest product
        # frame in the same physical leaf. Calls to out-of-line helpers stay separate.
        for fn,file,line in physical[0]:
            if category(fn,file)=='first-party':
                direct[fn]+=cpu; locations[(short(file),line,fn)]+=cpu; break
    table=lambda counter: '\n'.join(f'{100*v/total:8.3f}%  {v/1e6:10.6f}s  {key}' for key,v in sorted(counter.items(),key=lambda x:(-x[1],str(x[0])))[:35])
    lines=[f'# {name}', '', '[observed] samply 0.13.1; 1,000 Hz; release opt-level=3, thin LTO, debug=2, strip=false.',
        f'[observed] {count} positive-CPU samples; summed threadCPUDelta {total/1e6:.6f} CPU seconds.',
        '[observed] Percentages use summed positive threadCPUDelta, not wall time. Inclusive rows overlap.',
        '[observed] Functions include exact-PC DWARF inline frames (atos + rustfilt).',
        '[observed] Self is the innermost inline frame; allocator rows include libsystem_malloc even when Apple supplies no symbol name.', '', '## Exclusive self categories',table(cats),'', '## Top functions by self time',table(self_time),'','## Top functions by inclusive time',table(inclusive),'','## First-party source attribution in the physical leaf (includes its inlined std helpers)',table(direct),'','## Top first-party source locations',table(locations),'']
    # Separate each requested class in both rankings, not just an aggregate category.
    names_to_cat={}
    for t,frames in threads:
        for fs in frames:
            for fn,file,line in fs: 
                cat=category(fn,file)
                if fn not in names_to_cat or cat in ['first-party','driver']: names_to_cat[fn]=cat
    for cat in ['first-party','dependency/system','allocator','driver','unresolved application code']:
        for kind,counter in [('self',self_time),('inclusive',inclusive)]:
            lines += [f'## {cat}: top functions by {kind}',table(collections.Counter({k:v for k,v in counter.items() if names_to_cat.get(k)==cat})),'']
    (OUT/(name+'.txt')).write_text('\n'.join(lines))
    (OUT/(name+'.counts.json')).write_text(json.dumps({'cpu_us':total,'samples':count,'self_categories_us':cats,'direct_first_party_us':sum(direct.values())},indent=2)+'\n')
    print(name, 'CPU',total/1e6,'direct first party',sum(direct.values())/total)
    print(table(direct).splitlines()[:12])

if __name__=='__main__':
    for name in [a for a in sys.argv[1:] if not a.startswith('--')] or NAMES: summarize(name)
