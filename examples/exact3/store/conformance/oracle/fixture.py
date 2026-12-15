exec((here/'oracle/invalid.py').read_text())
def fixture(pkg):
    dest=pkg/'examples'/'defects'
    dest.mkdir(parents=True,exist_ok=True)
    (dest/'main.rs').write_text('mod subject; fn main() {subject::harvest::results();}\n')
    module=dest/'subject'
    module.mkdir(exist_ok=True)
    for name in ['generate.rs','reference.rs']:
        if (pkg/'src'/name).exists():
            shutil.copy(pkg/'src'/name,module/name)
    source=(pkg/'src/lib.rs').read_text()
    source=source.replace('#[cfg(test)]\nuse exact_store_memory','use exact_store_memory')
    source=source.replace('../tests/','../../../tests/')
    tests=(pkg/'src/tests.rs').read_text()
    probe=(here/'oracle/defects.rs').read_text()+(here/'oracle/probes.rs').read_text()
    (module/'mod.rs').write_text(source+'\npub mod harvest {\n'+tests+'\n'+probe+'\n}\n')
    output=run('cargo','run','--offline','--locked','--release','-p','exact-store-conformance','--example','defects',cwd=pkg)
    keys=[line for line in output.splitlines() if line.startswith('probe ')]
    assert keys
    if pkg==ref/'store'/crate:
        evidence['probe_keys']=keys
    else:
        assert keys==evidence['probe_keys'], keys
    return [line for line in output.splitlines() if line.startswith(('defect ','model '))]+invalid_batches(pkg)
