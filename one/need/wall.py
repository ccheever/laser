import json,glob,bisect,collections,sys
tot=0;c=collections.Counter();out=collections.Counter()
for f in sorted(glob.glob(sys.argv[1])):
    if 'syms' in f: continue
    p=json.load(open(f)); s=json.load(open(f[:-5]+'.syms.json')); st=s['string_table']
    ds=[d for d in s['data'] if d['debug_name'].startswith('ibex')]
    if not ds: continue
    d=ds[0]; rows=sorted((r['rva'],st[r['symbol']]) for r in d['symbol_table']); ks=[r[0] for r in rows]
    for t in p['threads']:
        if t['name']!=d['debug_name'] or not t.get('isMainThread',1): continue
        sa=t['samples'];fr=t['frameTable'];sk=t['stackTable']; ts=sa['time']; n0=len(ts); dt=[0]+[ts[q]-ts[q-1] for q in range(1,n0)]
        tot+=sum(dt)
        for n,x in enumerate(sa['stack']):
            # a sample stands for the time up to the next one
            k=dt[n+1] if n+1<n0 else 0
            if x is None: continue
            i=sk['frame'][x]; a=fr['address'][i]; res=t['funcTable']['resource'][fr['func'][i]]
            if res is None or res<0 or p['libs'][t['resourceTable']['lib'][res]]['debugName']!=d['debug_name']: c['(system)']+=k; continue
            c[rows[bisect.bisect_right(ks,a)-1][1][:70]]+=k
print('wall ms, main thread, all runs',round(tot,1))
for k,v in c.most_common(9): print(f'{v:8.1f} ms {100*v/tot:5.1f}% {k}')
