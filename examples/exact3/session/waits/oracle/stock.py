from integrate import isolate,browser,env,d,Path,shutil
def prepare():
    w=d/'stock'
    if not w.exists():
        shutil.copytree(env['RUST_TREE'],w,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
        isolate(w)
    return w
