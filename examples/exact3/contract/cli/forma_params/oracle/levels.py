import shutil,os,json
def collect(rust,work,oracle,libs,args,run,mode):
    tests=rust/'contract/cli/tests/it'
    serve=(tests/'forma_serve.rs').read_text().split('pub(crate) fn digest')[0]
    serve=serve[:serve.index('const CLONE')] + serve[serve.index('pub(crate) fn app'):]
    serve=serve.replace('let mut cmd = Command','crate::collect(dir); let mut cmd = Command')
    (work/'forma_serve.rs').write_text(serve)
    for src in [tests/'forma_levels.rs',oracle/'levels.rs',oracle/'adapter/packet.rs']:
        shutil.copy(src,work)
    os.environ["EXACT_ROOT"]=str(rust)
    os.environ['CARGO_BIN_EXE_contract']=str(work.parent/'debug/contract')
    opts=['--edition=2024','--test','levels.rs','-o','levels','-Awarnings']+args[4:]
    for name in ('exact_forma','contract_lower','serde_json'):
        opts+=['--extern',name+'='+str(libs[name])]
    (work/'levels.args').write_text('\n'.join(opts)+'\n')
    run(['rustc','@levels.args'])
    path=work/'designs.tsv'
    path.unlink(missing_ok=True)
    report=run(['./levels','--test-threads=1'])
    assert '10 passed' in report
    output=oracle/'designs.tsv'
    if mode=='capture': shutil.copy(path,output)
    assert path.read_bytes()==output.read_bytes()
    return len(path.read_text().splitlines())

def tests(oracle,literal):
    s=(oracle/'levels.lsrk').read_text()
    for i,line in enumerate((oracle/'designs.tsv').read_text().splitlines()):
        _,b,y=line.split('\t')
        s+=f'\n@export_abi\npub fn test_cli_fp_design_{i}() -> bool:\n\treturn cli_fp_case(b: {literal(bytes.fromhex(b))},expected: {literal(y.encode())})\n'
    return s
