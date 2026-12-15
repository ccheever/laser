"""Exercise both Wasm builds in the disposable tracks harness."""
def enable(folder):
    assert folder.name=='tracks'
    path=folder/'oracle/wasm.py'
    text=path.read_text()
    if 'assert "LaserArena" in blocked' not in text: return
    runner=folder/'oracle/wasm.js'
    source=runner.read_text()
    # Internal arena growth can detach the old Node buffer.
    source=source.replace('bytes[ptr]','new Uint8Array(w.memory.buffer)[ptr]')
    source=source.replace('view.set','new DataView(w.memory.buffer).set').replace('view.get','new DataView(w.memory.buffer).get')
    runner.write_text(source)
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
