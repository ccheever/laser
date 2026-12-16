import shutil,os,json
def collect(rust,work,oracle,libs,args,run,mode):
    tests=rust/'contract/cli/tests/it'
    serve=(tests/'forma_serve.rs').read_text().split('pub(crate) fn digest')[0]
    serve=serve[:serve.index('const CLONE')] + serve[serve.index('pub(crate) fn app'):]
    serve=serve.replace('let mut cmd = Command','crate::collect(dir); let mut cmd = Command')
    (work/'forma_serve.rs').write_text(serve)
    for src in [tests/'forma_levels.rs',oracle/'levels.rs',oracle/'adapter/packet.rs']:
        shutil.copy(src,work)
    uses=(rust/'contract/cli/src/forma_uses.rs').read_text()
    (work/'reference_reads.rs').write_text(uses[uses.index('#[derive(Default)]'):uses.index('/// Every site whose style')])
    shutil.copy(oracle/'code.rs',work)
    shutil.copy(oracle/'extra.rs',work)
    shutil.copy(oracle/'spans.rs',work)
    shutil.copy(oracle/'adapter/packet.rs',work/'fp_packet.rs')
    (work/'loans.rs').write_text((oracle/'adapter/loans.rs').read_text().replace('crate::forma_levels::','crate::level_api::'))
    os.environ["EXACT_ROOT"]=str(rust)
    os.environ['CARGO_BIN_EXE_contract']=str(work.parent/'debug/contract')
    opts=['--edition=2024','--test','levels.rs','-o','levels','-Awarnings']+args[4:]
    for name in ('exact_forma','contract_lower','serde_json','exact_plan'):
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
    if mode=='capture': shutil.copy(work/'extra.tsv',oracle)
    assert (work/'extra.tsv').read_bytes()==(oracle/'extra.tsv').read_bytes()
    if mode=='capture': shutil.copy(work/'code.tsv',oracle)
    assert (work/'code.tsv').read_bytes()==(oracle/'code.tsv').read_bytes()
    if mode=='capture': shutil.copy(work/'spans.tsv',oracle)
    assert (work/'spans.tsv').read_bytes()==(oracle/'spans.tsv').read_bytes()
    return len(path.read_text().splitlines())

def tests(oracle,literal):
    s=(oracle/'levels.lsrk').read_text()
    for i,line in enumerate((oracle/'designs.tsv').read_text().splitlines()):
        _,b,y,roles=line.split('\t')
        s+=f'\n@export_abi\npub fn test_cli_fp_design_{i}() -> bool:\n\treturn cli_fp_case(b: {literal(bytes.fromhex(b))},expected: {literal(y.encode())})\n'
        if i<3:
            s+=f'\n@export_abi\npub fn test_cli_fp_roles_{i}() -> bool:\n\tlet b={literal(bytes.fromhex(b))}\n'
            for key,idx in zip(['','-exact-','AccentColor','accentcolor','secondary-label','missing'],json.loads(roles)):
                s+=f'\tif cli_fp_role(b:,key: {literal(key.encode())})!={idx if idx is not None else 4294967295}: return false\n'
            s+='\treturn cli_fp_role(b:,key: b"\\xff")==CLI_FP_NONE\n'
        if i==2:
            row=json.loads(y)[0]
            one=row[0]["tuples"][0]
            s+='\n@export_abi\npub fn test_cli_fp_abi() -> bool:\n'
            s+=f'\tlet b={literal(bytes.fromhex(b))}\n'
            s+='\tlet p=cli_fp_at(b:,list: b.read_u32_le(4),i: 0)\n\tvar dst: FixedArray[u8,4096]=fixed_new()\n'
            for op,expected in enumerate([row[0],row[1],row[0]["levels"],*[ [one["level"][side],one["name"][side]] for side in ("light","dark") ]]):
                result=json.dumps(expected,ensure_ascii=False,separators=(',',':')).encode()
                count=1 if op==0 else 0
                s+=f'\tif cli_fp_answer(b:,p:,op: {op},count: {count},edit dst: dst.as_mut_slice())!={len(result)}: return false\n'
                s+=f'\tif not dst.as_slice().eq_at(0,{literal(result)}): return false\n'
            s+='\tif cli_fp_answer(b:,p:,op: 5,count: 0,edit dst: dst.as_mut_slice())!=-2: return false\n'
            s+='\tif cli_fp_answer(b:,p: b.len,op: 0,count: 0,edit dst: dst.as_mut_slice())!=-2: return false\n'
            s+='\treturn cli_fp_answer(b:,p:,op: 0,count: 1,edit dst: dst.as_mut_slice().take_mut(1))==-1\n'
    return s
