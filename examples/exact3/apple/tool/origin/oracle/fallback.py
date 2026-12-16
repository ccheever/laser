"""Rust answer controls for the entries that need a controlled device completion."""
import collections,json,os,re,subprocess
from bypass import body,control
from integration import put

additional={
    'account_origin.archive':('assets',''),
    'origin_product.build':('build',''),
    'origin_product.build_probe':('build',''),
    'origin_product.product_archive':('product_archive','let catalogue=cat;'),
    'origin_product.archive':('assets','let catalogue=cat;'),
    'origin_product.build_target_origin_archive_with_options':('at_build_target_origin_archive',
        'let (deployment_target,literal_colours,debug_info,appkit_host)=(deploy,literal,debug,appkit);'),
    'origin_product.identifiers':('assets','let (header,swift)=(h,s);'),
    'origin_product.link':('link','let (identifier,simulator)=(id,sim);'),
}
# These are forwarding overloads. Each calls the checked implementation
# with the same defaults as stock and contains no direct K operation.
forwarders={'account_origin.select','origin.admit_ios_collection','origin_product.build_target_origin_archive'}

def inject(root,tree,modules):
    inventory=set()
    for unit,filename in [('account_origin','account'),('origin','origin'),('origin_product','product')]:
        text=(root/'oracle/adapter'/(filename+'.rs')).read_text()
        inventory.update(unit+'.'+name for name in re.findall(r'^ *(?:pub(?:\(super\))? )fn (\w+)\(',text,re.M))
    covered={a+'.'+b for a,b,*_ in control}|additional.keys()
    assert inventory-covered==forwarders,inventory-covered
    for unit in ['account_origin','origin_product']:
        path=modules/(unit+'.rs')
        stock=(tree/'apple/tool/src/build'/path.name).read_text()
        src=path.read_text()
        if unit=='origin_product':
            i=stock.index('fn link_notebook(')
            src+='\n'+stock[i:stock.index('\n}',i)+2]+'\n'
        for key,(_,aliases) in additional.items():
            group,name=key.split('.')
            if unit!=group:continue
            i=src.index('{',src.index('fn '+name+'('))+1
            original=body(stock,name)
            src=src[:i]+f'\nif std::env::var("ORIGIN_FALLBACK").as_deref()==Ok("{key}"){{\n{aliases}\nreturn (||{{{original}\n}})();\n}}\n'+src[i:]
        put(path,src)
    return sorted(inventory)

def check(binary,tree,settings,files,expected,counts,folder):
    results={}
    trace=folder/'fallback.trace'
    for key,(entry,_) in additional.items():
        name=entry if entry.startswith('at_') else 'at_origin_'+entry
        trace.unlink(missing_ok=True)
        for f in files:f.unlink(missing_ok=True)
        p=subprocess.run([binary,'harvest_origin_vectors','--test-threads=1'],cwd=tree,text=True,
               env=dict(settings,ORIGIN_TRACE=str(trace),ORIGIN_FALLBACK=key),
               stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=240)
        assert p.returncode==0 and '5 passed;' in p.stdout,p.stdout[-800:]
        assert [json.loads(p.read_text()) for p in files]==expected,key
        remaining=collections.Counter(trace.read_text().splitlines())[name]
        assert remaining<counts[name],(key,name,remaining,counts[name])
        results[key]=dict(entry=name,positive=counts[name],bypassed=remaining)
        print('stock fallback',key,counts[name],remaining,flush=True)
    return results
