"""Link the private Rust reference example against the freshly built K library."""
import json
import check as c


def run(local):
    folder=c.target_dir/"forma-group-export/stock"
    path=folder/"forma/examples/export/main.rs"
    saved=path.read_text()
    main=saved.split('fn main(){samples::harvest()}')[0]
    for name in ['named','field','cwide','json_wire','tokens','contexts']:
        main=main.replace('fn '+name+'(', 'pub(crate) fn '+name+'(')
    lib=c.abi/'libexport_k.rlib'
    try:
        c.write(path,main+(local/'stress.rs').read_text())
        c.run("rustc","--edition=2021","--crate-name=export_k","--crate-type=rlib","-O",c.abi/"forma.rs","-o",lib)
        c.cargo(folder,"rustc","-p","exact-forma","--example","export","--","--extern","export_k="+str(lib),"-Lnative="+str(c.abi),"-lstatic=forma")
        counts=json.loads(c.run(c.target_dir/'release/examples/export'))
        tags=counts.pop('tag_bytes')
        assert tags==256 and len(counts)>=14 and min(counts.values())>=1000000
        print('Generated comparisons',counts,flush=True)
        c.stage['generated']=dict(seed=1717,tag_bytes=tags,counts=counts)
    finally:
        c.write(path,saved)
