"""Run a self-contained K test suite on Wasm, including local arenas."""
def run_wasm(run,laser,work,source,runner,expected):
    text=source.replace('@export_abi\n','').replace('pub fn test_gd_', '@export_abi\npub fn test_gd_')
    src=work/'arena_replay.lsrk'
    src.write_text(text)
    module=work/'arena_replay.wasm'
    run(laser,'build',src,'--target=wasm32','--release','--lean','--wasm-ld-arg=-zstack-size=2097152','-o',module)
    passed=int(run('node',runner,module))
    assert passed==expected,(passed,expected)
    print('Wasm with arena storage',passed,flush=True)
    return passed
