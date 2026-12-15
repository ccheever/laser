"""Link the K library into the shipping WebGame shell and compare Wasm exports."""
def run_web():
    overlay()
    target='wasm32-unknown-unknown'
    app='exact-game-easel' if package.endswith('pictures') else package
    sibling=Path(shutil.which(ar)).with_name('clang')
    clang=env.get('WASM_CC') or (sibling if sibling.is_file() else 'clang')
    run(clang,'-O3','-std=c11','-ffp-contract=off','--target='+target,'-ffreestanding',
        '-DLASER_FREESTANDING','-c','native/port.c','-o','web.o')
    run(ar,'rcs','libweb.a','web.o')
    for arm in ('reference','candidate'):
        if arm=='candidate':
            install()
            shutil.copy(work/'libweb.a',crate/'libport.a')
        out=run('cargo','build','--offline','--locked','-p',app,'--release','--target',target,'--lib','--message-format=json',cwd=game)
        artifacts=[json.loads(line) for line in out.splitlines() if line.startswith('{')]
        binary,=[name for item in artifacts if item.get('reason')=='compiler-artifact'
                 and item['target']['name']==app.replace('-','_')
                 for name in item['filenames'] if name.endswith('.wasm')]
        shutil.copy(binary,work/(arm+'.wasm'))
    trace=run('node',oracle/'shell.mjs')
    evidence['web']=json.loads(trace)
    print(trace)
