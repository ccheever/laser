from .trace import instrument, traced
import hashlib, os, shutil, subprocess
from pathlib import Path

def install(root,work,tree,rust,run):
    adapters=root/'oracle/adapter'
    traced(root,work)
    lib=work/'libcli_k.rlib'
    link=['-L','native=.', '-l','static=publisher']
    run(3,'bindings',['rustc','--edition=2024','--crate-name','cli_k','--crate-type','rlib','-O','traced.rs',*link,'-l','static=seams','-l','static=store','-l','static=edit','-o',lib])
    shutil.copyfile(adapters/'path.rs',work/'path.rs')
    run(3,'path_constant',['rustc','--edition=2024','-O','path.rs',*link,'-o','path'])
    run(3,'emit_constant',['./path'])
    shutil.copyfile(adapters/'diagnostic.rs',tree/'contract/cli/src/publish_diagnostic.rs')
    shutil.copyfile(adapters/'plan.rs',tree/'contract/cli/src/publish_plan_loan.rs')
    for module in ['surface','reach','publication']:
        rel='contract/cli/src/'+module+'.rs'
        ref=(rust/rel).read_text()
        path=adapters/(module+'.rs')
        if not path.exists(): continue
        tests=ref[ref.index('#[cfg(test)]\nmod tests {'):] if '#[cfg(test)]\nmod tests {' in ref else ''
        code=path.read_text()
        if module=='publication': code+=host_publication(ref)
        if module=='surface':
            shape=ref[ref.index('pub(super) fn shape('):ref.index('#[cfg(test)]')]
            code+='\n'+shape.replace('pub(super) fn shape(', 'fn wide_shape(')
        (tree/rel).write_text(instrument(module,code)+'\n// '+hashlib.sha256(lib.read_bytes()).hexdigest()+'\n'+tests)
    # Adapt just the callback parameter in the scratch provider. Its
    # decision body, including the source-ID queries, is unchanged.
    auth=tree/'contract/cli/src/manifest/auth.rs'
    src=(rust/'contract/cli/src/manifest/auth.rs').read_text()
    assert src.count('sources: &crate::sources::Sources,')==1
    auth.write_text(src.replace('sources: &crate::sources::Sources,', "sources: &crate::reach::SourceLease<'_>,"))
    os.environ.update(CLI_WORK=str(work),RUSTC_WRAPPER=str(root.parent/'oracle/adapter/compiler.py'),
        RUSTDOCFLAGS='-L dependency='+str(work)+' --extern cli_k='+str(lib))

def host_publication(ref):
    # Retain descriptor primitives, entropy and the typed error schema only.
    def part(a,b):
        begin=ref.index(a)
        return ref[begin:ref.index(b,begin)]
    lock=part('fn lock_output(', 'fn absolute_file(')
    lock=lock.replace('Result<File, CompileError>','Result<File, EffectFailure>').replace(
        'let refuse = |error| output_error(path, error);','let refuse = EffectFailure::from;')
    lock=lock[:lock.index('WouldBlock =>')]+'''WouldBlock => EffectFailure::tag(3),
        '''+lock[lock.index('fs::TryLockError::Error'):]
    host=lock+part('fn absolute_file(', 'fn output_error(')
    # The diagnostic visitor discards each row. It cannot yield a journal.
    shape=part('#[derive(Serialize, Deserialize)]','struct Transaction {')
    host+=shape.replace('#[derive(Serialize, Deserialize)]','#[allow(dead_code)]\n#[derive(Deserialize)]\n#[serde(rename="Artifact")]').replace('struct Artifact {','struct RejectedRow {')
    seed=part('    fn id(&self) -> String {','    fn slot(')
    host+=seed.replace('fn id(&self)', 'fn publication_id(stage: &Path)').replace('self.stage','stage').replace(
        'crate::plan_digest(seed.as_bytes())[..32].to_owned()', '''{
        let mut dst=[0;32];
        assert!(cli_k::cli_publish_id(seed.as_bytes(),&mut dst).unwrap());
        String::from_utf8(dst.to_vec()).unwrap()
    }''')
    host+=part('fn parent_and_name(', 'struct Slot {')
    host+=part('fn identity(', '#[cfg(test)]\nmod tests {')
    assert not any(token in host for token in ('struct Artifact {','struct Slot {','impl Transaction','Vec<Artifact>', 'output_error('))
    return host
