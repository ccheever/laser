import check as c
import json,os,subprocess

def compare():
    cmd=['cargo','build','--offline','--locked','-p','exact-route','-p','exact-core','-p','exact-location','--message-format=json']
    print(*cmd,flush=True)
    env=dict(os.environ,RUSTFLAGS='')
    artifacts=subprocess.check_output(cmd,cwd=c.tree,text=True,env=env)
    deps={}
    paths=set()
    for line in artifacts.splitlines():
        obj=json.loads(line)
        if obj['reason']!='compiler-artifact': continue
        for path in obj['filenames']:
            if path.endswith(('.rlib','.so','.dylib')):
                deps[obj['target']['name']]=path
                paths.add(str(c.P(path).parent))
    source=(c.rust/c.pkg/'src/routing.rs').read_text()
    geom=source[source.index('pub(super) fn viewport_geometry_from_fold'):source.index('pub(super) fn width_class')].replace('pub(super) fn','fn')
    src=c.P('oracle/campaign.rs').read_text().replace('// GEOMETRY',geom).replace('// TRANSPORT',c.P('oracle/adapter/transport.rs').read_text())
    fences=source[source.index('    fn push_queue_fence('):source.index('    #[cfg(exact_core_no_std)]', source.index('    fn push_queue_fence('))]
    src+='\n'+c.P('oracle/fences.rs').read_text().replace('// STOCK FENCES',fences)
    src+='\n'+c.P('oracle/adapter/sizes.rs').read_text()+'\n'+c.P('oracle/adapter/names.rs').read_text()+'\n'+c.P('oracle/adapter/top.rs').read_text()+'\n'+c.P('oracle/adapter/display.rs').read_text()
    (c.work/'campaign.rs').write_text(src)
    args=['rustc','--edition=2021','--cfg','exact_back_fence_active','--cfg','feature="development"','-O','campaign.rs','-L','abi','-lstatic=routes','-lstatic=provider']
    options=[arg for name in ['exact_route','exact_core','exact_location'] for arg in ['--extern',name+'='+deps[name]]]
    for path in sorted(paths): options+=['-L','dependency='+path]
    subprocess.run(args+options,cwd=c.work,check=True)
    data=subprocess.check_output(['./campaign'],cwd=c.work,text=True)
    print(data,flush=True)
    counts=list(map(int,data.split()))
    assert counts[0]==counts[1]==1000000 and counts[3]==2000000 and counts[4]==counts[1] and 0<counts[2]<counts[1] and counts[5]==1000000 and counts[6:]==[counts[1],counts[3]] and all(counts)
    return dict(commands=[' '.join(cmd),' '.join(args)+' with Cargo artifacts','./campaign'],seed=1209,
                geometry=counts[0],turns=counts[1],refusals=counts[2],projections=counts[3],locations=counts[4],displays=counts[6],fences=counts[5],publication=counts[7])
