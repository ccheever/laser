"""Run the old bounded harnesses as well as the new arena-capable builds.
Only change the disposable copies while the group checks expect a missing
Wasm runtime. Drop these branches once the groups update their harnesses.
"""
def enable(folder):
    runner=folder/'oracle/wasm.js'
    source=runner.read_text()
    if 'assert "LaserArena"' in (folder/('oracle/check.py' if folder.name=='sizing' else 'oracle/wasm.py')).read_text():
        # Internal arena growth can detach the old Node buffer.
        source=source.replace('bytes[ptr]','new Uint8Array(w.memory.buffer)[ptr]')
        source=source.replace('view.set','new DataView(w.memory.buffer).set').replace('view.get','new DataView(w.memory.buffer).get')
        runner.write_text(source)
    if folder.name=='sizing':
        path=folder/'oracle/check.py'
        text=path.read_text()
        if 'assert "LaserArena" in error' not in text: return
        start=text.index('    error=run(laser,"build",src,*flags,reject=True)')
        end=text.index('    src.write_text(bounded(kernel))',start)
        text=text[:start]+'''    run(laser,"build",src,*flags,"--wasm-ld-arg","-zstack-size=1048576")
    direct=int(run("node","oracle/wasm.js",output))
    assert direct==len(axes.splitlines())
'''+text[end:]
        path.write_text(text.replace('arena_error=error.splitlines()[:2]','arena_axes=direct'))
    if folder.name=='tracks':
        path=folder/'oracle/wasm.py'
        text=path.read_text()
        if 'assert "LaserArena" in blocked' not in text: return
        start=text.index('    blocked=run(')
        end=text.index('    src=prod+',start)
        text=text[:start]+text[end:]
        start=text.index('    for var,ty,n in')
        text=text[:start]+'''    raw.write_text(src.replace("@export_abi\\n","").replace("pub fn test_gd_", "@export_abi\\npub fn test_gd_"))
    run(laser,"build",raw,"--target=wasm32","--release","--lean","--wasm-ld-arg=-zstack-size=2097152","-o",work/"arena.wasm")
    direct=int(run("node","oracle/wasm.js",work/"arena.wasm"))
    assert direct==len(tests)+private
'''+text[start:]
        path.write_text(text.replace('arena_error=blocked.splitlines()[:2]','arena_tests=direct'))
