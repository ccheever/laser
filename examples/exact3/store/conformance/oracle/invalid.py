# Fault the generator of a separate example only. Both drivers see
# identical invalid operations and a builder which must never run.
def invalid_batches(pkg):
    dest=pkg/'examples/invalid_batches'
    module=dest/'subject'
    module.mkdir(parents=True,exist_ok=True)
    (dest/'main.rs').write_text('mod subject; fn main() {subject::invalid_batches();}\n')
    source=(pkg/'src/lib.rs').read_text().replace('../tests/','../../../tests/')
    source+=r'''
pub fn invalid_batches() {
    use exact_store_memory::Directories;
    for seed in 0..4 {
        let result=drive_with_batch(&Directories::default(),Path::new("reference"),seed,1,false,
            |_| panic!("candidate batch built before reference validation"));
        println!("defect invalid_{seed} {}",result.unwrap_err());
    }
}
'''
    (module/'mod.rs').write_text(source)
    if (pkg/'src/reference.rs').exists():
        shutil.copy(pkg/'src/reference.rs',module/'reference.rs')
    generator=(pkg/'src/generate.rs').read_text()
    start=generator.index('pub(crate) fn new(seed: u64)')
    end=generator.index('{',start)+1
    generator=generator[:end]+'''
        CASE.store(seed,std::sync::atomic::Ordering::Relaxed);
    '''+generator[end:]
    generator+='\nstatic CASE: std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(0);\n'
    start=generator.index('pub(crate) fn next(')
    end=generator.index('{', start)+1
    generator=generator[:end]+'''
        if step==0 {
            use exact_store_api::{MAX_BATCH_BYTES, RESERVED_PREFIX};
            let bad=match CASE.load(std::sync::atomic::Ordering::Relaxed) {
                0=>Operation::Delete(vec![]),
                1=>Operation::Delete(vec![1;1025]),
                2=>Operation::Put(RESERVED_PREFIX.to_vec(),vec![1]),
                _=>Operation::Put(vec![1],vec![0; MAX_BATCH_BYTES]),
            };
            return Step::Commit(vec![bad,Operation::Delete(vec![])],Durability::Strict);
        }
    '''+generator[end:]
    (module/'generate.rs').write_text(generator)
    output=run('cargo','run','--offline','--locked','--release','-p','exact-store-conformance','--example','invalid_batches',cwd=pkg)
    lines=output.splitlines()
    assert lines and all('(reference batch)' in line for line in lines),lines
    return lines
