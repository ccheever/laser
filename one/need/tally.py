import json,sys,glob,collections,bisect
self_=collections.Counter(); incl=collections.Counter(); threads=collections.Counter()
for f in sorted(glob.glob(sys.argv[1])):
    if f.endswith('.syms.json'): continue
    p=json.load(open(f)); s=json.load(open(f[:-5]+'.syms.json'))
    st=s['string_table']; tabs={}
    for d in s['data']:
        rows=sorted((r['rva'],r['size'],st[r['symbol']]) for r in d['symbol_table'])
        tabs[d['debug_name']]=([r[0] for r in rows],rows)
    libs=p['libs']
    for t in p['threads']:
        sa=t['samples']; fr=t['frameTable']; fn=t['funcTable']; rs=t['resourceTable']; sk=t['stackTable']; sarr=t.get('stringArray') or p['shared']['stringArray']
        def name(i):
            fu=fr['func'][i]; r=fn['resource'][fu]; a=fr['address'][i]
            if r is None or r<0: return sarr[fn['name'][fu]]
            lib=libs[rs['lib'][r]]['debugName']; k=tabs.get(lib)
            if k:
                j=bisect.bisect_right(k[0],a)-1
                if j>=0: return f'{k[1][j][2][:100]} [{lib[:22]}]'
            return f'{hex(a)} [{lib[:22]}]'
        cache={}
        w=sa.get('weight'); cpu=sa.get('threadCPUDelta')
        for n,x in enumerate(sa['stack']):
            if x is None: continue
            if cpu and not cpu[n]: continue
            k=1
            threads[t['processName'][:20]+'/'+t['name'][:20]]+=k
            i=sk['frame'][x]; self_[cache.setdefault(i,name(i))]+=k
            seen=set()
            while x is not None:
                i=sk['frame'][x]; nm=cache.setdefault(i,None) or name(i); cache[i]=nm
                if nm not in seen: seen.add(nm); incl[nm]+=k
                x=sk['prefix'][x]
n=sum(self_.values()); print('samples with CPU use',n,dict(threads.most_common(6)))
print('--- self'); [print(f'{100*v/n:5.1f}% {k}') for k,v in self_.most_common(32)]
if len(sys.argv)>2: print('--- inclusive'); [print(f'{100*v/n:5.1f}% {k}') for k,v in incl.most_common(int(sys.argv[2]))]
