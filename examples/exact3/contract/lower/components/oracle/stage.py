from pathlib import Path
import shutil, os
root=Path(__file__).resolve().parent
tree=Path(os.environ['RUST_TREE']).resolve()
work=Path(os.environ['CARGO_TARGET_DIR']).resolve()/'lower_components'
def stage(name='workspace'):
    ref=work/name
    for part,skip in [('', 'contract'),('contract','lower')]:
        p=ref/part
        p.mkdir(parents=True,exist_ok=True)
        for sub in (tree/part).iterdir():
            if sub.name in [skip,'.git','target']: continue
            dest=p/sub.name
            if name == 'workspace' and part == 'contract' and sub.name == 'types':
                if dest.is_symlink(): dest.unlink()
                elif dest.exists(): shutil.rmtree(dest)
                shutil.copytree(sub, dest)
                with (dest/'src/lib.rs').open('a') as out:
                    out.write((root/'adapter/scope_metadata.rs').read_text())
                continue
            if dest.is_symlink() and dest.readlink()==sub: continue
            if dest.is_symlink(): dest.unlink()
            dest.symlink_to(sub)
    target=ref/'contract/lower'
    if target.exists(): shutil.rmtree(target)
    shutil.copytree(tree/'contract/lower',target,symlinks=True)
    return ref
if __name__=='__main__':
    src=stage('reference')/'contract/lower/src'
    with (src/'components_tests.rs').open('ab') as out:
        out.write((root/'harvest.rs').read_bytes())
    with (src/'components_tests.rs').open('a') as out:
        out.write('\nmod graph {\n'+(root/'graph.rs').read_text()+'\n}\n')
        out.write((root/'graph_cases.rs').read_text())
        original=(tree/'contract/lower/src/components_tests.rs').read_text()
        out.write('\nfn workload(components:usize,calls:usize)->contract_syntax::File {\n')
        out.write(original[original.index('    let mut source'):original.index('    let checked')])
        out.write('file\n}\n')
        out.write((root/'derives.rs').read_text()+(root/'derive_cases.rs').read_text())
        out.write((root/'region_cases.rs').read_text())
        out.write((root/'literal.rs').read_text()+(root/'policy_cases.rs').read_text())
        out.write((root/'call_cases.rs').read_text())
        out.write((root/'contexts.rs').read_text()+(root/'context_cases.rs').read_text())
        out.write((root/'inputs.rs').read_text())
        out.write((root/'view.rs').read_text()+(root/'view_cases.rs').read_text())
        out.write((root/'style_tree.rs').read_text()+(root/'style_cases.rs').read_text())
    sharing=src/'sharing.rs'
    text=sharing.read_text()
    sharing.write_text(text[:text.rindex('}')]+(root/'reads.rs').read_text()+(root/'share_cases.rs').read_text()+'\n}\n')
    with (src/'components_frames.rs').open('a') as out:
        out.write((root/'project_cases.rs').read_text())
