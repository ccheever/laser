# Cargo 1.100.1 may build different rlibs with identical package, feature
# and profile fields for build scripts and tests. Follow the fingerprint
# of each actual edge. Artifact order is unspecified on a cold build.
def product_graph(run, work, rust, level):
    records = run(level, 'cargo', 'test', '--offline', '--locked', '-p', 'exact-core-products',
                  '--test', 'selection', '--no-run', '--message-format=json', cwd=rust)
    dep = work/'deps'
    if dep.exists():
        shutil.rmtree(dep)
    dep.mkdir()
    rlibs = {}
    def direct(filename):
        directory = P(filename).parents[1]/'fingerprint'
        [entry] = directory.glob('*.json')
        rows = json.loads(entry.read_text())['deps']
        return {name:rlibs[(name,digest.to_bytes(8,'little').hex())]
                for _,name,_,digest in rows if (name,digest.to_bytes(8,'little').hex()) in rlibs}
    for a in map(json.loads,records.splitlines()):
        name = a.get('target',{}).get('name')
        if 'core-products' in a.get('package_id',''):
            if a['reason']=='build-script-executed':
                original = P(a['out_dir'])
            if name=='build-script-build':
                build = a['filenames'][0]
            if name=='selection':
                executable = a['executable']
        for f in a.get('filenames',[]):
            if f.endswith('.rlib'):
                stamp = P(f).parents[1]/'fingerprint'/('lib-'+name)
                rlibs[name,stamp.read_text().strip()] = f
            if f.endswith(('.rlib','.so','.dylib')):
                link = dep/P(f).name
                if not link.exists():
                    link.symlink_to(f)
    test = direct(executable)
    engine = direct(test['exact_core_engine'])
    runtime = {**engine,**test}
    # SHA-256 is used by the Android build script only.
    for (name,_),f in rlibs.items():
        if name=='sha2':
            runtime[name]=f
    return original, executable, direct(build), runtime
