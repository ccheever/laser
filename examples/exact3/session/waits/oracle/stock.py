from integrate import isolate,browser,env,d,Path,shutil
if __name__=='__main__':
    w=d/'stock'
    if not w.exists():
        shutil.copytree(env['RUST_TREE'],w,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
        isolate(w)
    print(browser(w))
