# Keep these integration probes separate from the unmodified Rust suites.
# Exercise the Rust Step values decoded by the actual private adapter.
encoder=(here/'oracle/main.rs').read_text()
encoder=encoder[encoder.index('use exact_store_api::{Bound'):encoder.index('fn main()')]
encoder=encoder.replace('use generate::','use super::generate::')
(src/'lane_vectors.txt').write_bytes((here/'oracle/vectors.txt').read_bytes())
(src/'lane_stream.rs').write_text(encoder+(here/'oracle/stream.rs').read_text())
lib=src/'lib.rs'
original=lib.read_text()
package=['--release','-p','exact-store-conformance','--lib']
try:
    lib.write_text(original+'\n#[cfg(test)]\nmod lane_stream;\n'+(here/'oracle/growth.rs').read_text())
    evidence['linked_probes']=suite('linked',*package,'--','lane_stream::','reference_growth::')
    # Replace the linked K object, leaving the adapter, expected bytes
    # and ordinary tests alone. Restore the original archive even on failure.
    assert code.count('z>>30')==1
    shifted=s/'shifted'
    shifted.mkdir(exist_ok=True)
    (shifted/'store.lsrk').write_text(code.replace('z>>30','z>>29'))
    run(laser,'build','store.lsrk','--release','--lean','--target=native64','--emit-abi','abi',cwd=shifted)
    run('clang','-std=c11','-O3','-ffp-contract=off','-c','abi/store.c','-o','store.o',cwd=shifted)
    run('ar','rcs','libstore.a','store.o',cwd=shifted)
    archive=s/'libstore.a'
    saved=archive.read_bytes()
    try:
        shutil.copyfile(shifted/'libstore.a',archive)
        log=run('cargo','test','--offline','--locked',*package,'lane_stream::',cwd=work,negative=True)
        (s/'shifted.log').write_text(log)
        assert 'stream mismatch' in log and 'test result: FAILED' in log, log[-1000:]
        evidence['linked_probes']['shift_30_to_29']='rejected'
    finally:
        archive.write_bytes(saved)
finally:
    lib.write_text(original)
    (src/'lane_stream.rs').unlink()
    (src/'lane_vectors.txt').unlink()
