smoke=Path('oracle/session.rs').read_text()
(work/'reference.rs').write_text((src/'src/lib.rs').read_text()+'\n'+smoke)
rust('reference','reference.rs')
run('./reference')
expected=(work/'session.bytes').read_bytes()
folder=root/'vendor/logic/abi'
def unit(name):
    return (folder/(name+'.lsrk')).read_text()
parts=(folder/'order').read_text().split()
(work/'state.lsrk').write_text('\n'.join(map(unit,['types','session','owner'])))
run(laser,'build','state.lsrk','--owner','LabiRecorders','--lean','--release','--emit-abi','owner')
run('clang','-O3','-ffp-contract=off','-c','owner/state.c','-o','state.o',quiet=True)
# Compile the application and wire module together so shared helpers have
# one definition. The native record owner stays in a separate object.
units=[unit(p) for p in parts if p not in ('types','header','vendor/base/text')]
(work/'combined.lsrk').write_text(source+'\n'+'\n'.join(units))
log=run(laser,'build','combined.lsrk','--lean','--release','--emit-abi','.')
data['integrated_lean']=re.search(r'(\d+/\d+) CheckIr sites approved',log)[1]
run('clang','-O3','-ffp-contract=off','-c','combined.c','-o','app.o',quiet=True)
env.update(LABI_BINDINGS=str(work/'combined.rs'),LABI_OWNER=str(work/'owner/state.rs'),
           K_ABI=str(work/'combined.rs'))
controls()
original_deps=deps
deps='exact_data_seam exact_plan'
rust('libexact_logic_abi.rlib',folder/'adapter/lib.rs',
     ['--crate-name','exact_logic_abi','--crate-type=rlib','-Cmetadata=k_logic'])
libs['exact_logic_abi']=str(work/'libexact_logic_abi.rlib')
deps=original_deps
(work/'module.rs').write_text(Path('oracle/adapter/lib.rs').read_text()+'\n'+smoke)
rust('module','module.rs',['-C','link-arg=state.o'],True)
run('./module')
assert (work/'session.bytes').read_bytes()==expected
offset=count=0
while offset<len(expected):
    offset+=4+int.from_bytes(expected[offset:offset+4],'little')
    count+=1
assert offset==len(expected) and count
data['export_requests']=count
data['session_bytes']=len(expected)
data['session_sha256']=hashlib.sha256(expected).hexdigest()

baseline=expected
for entry in ('duo_loan','duo_answer','duo_bad_arguments'):
    reject(entry,'module',artifact=work/'session.bytes')
