"""Link the K library into the shipping WebGame shell and compare Wasm exports."""
def run_web():
    overlay()
    target='wasm32-unknown-unknown'
    app='exact-game-easel' if package.endswith('pictures') else package
    binary=Path(env['CARGO_TARGET_DIR']).resolve()/target/'release'/(app.replace('-','_')+'.wasm')
    clang=Path(shutil.which('llvm-ar')).with_name('clang')
    run(clang,'-O3','-std=c11','-ffp-contract=off','--target='+target,'-ffreestanding',
        '-DLASER_FREESTANDING','-c','native/port.c','-o','web.o')
    run('llvm-ar','rcs','libweb.a','web.o')
    for arm in ('reference','candidate'):
        if arm=='candidate':
            install()
            shutil.copy(work/'libweb.a',crate/'libport.a')
        run('cargo','build','--offline','--locked','-p',app,'--release','--target',target,'--lib',cwd=game)
        shutil.copy(binary,work/(arm+'.wasm'))
    trace=run('node',oracle/'shell.mjs')
    evidence['web']=json.loads(trace)
    print(trace)
