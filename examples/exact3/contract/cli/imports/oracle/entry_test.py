"""Prove that the unmodified alias and directory swap test enters K."""
from collections import Counter
from group_runner import run,repo,work,evidence

def check():
    tree=work/'tree'
    trace=work/'entry.txt'
    trace.write_text('')
    name='sources::entry_file::tests::a_validated_entry_cannot_be_redirected_before_its_read'
    out=run(3,'entry_capture',['cargo','test','--offline','--locked','-p','contract','--lib','--','--exact',name],
            cwd=tree,RUSTC_WRAPPER=str(repo.parent/'oracle/adapter/compiler.py'),CLI_WORK=str(work),
            CARGO_TARGET_DIR=str(tree/'target'),CARGO_PROFILE_TEST_DEBUG='0',IMPORT_TRACE=str(trace))
    assert 'test '+name+' ... ok' in out
    calls=Counter(line.split('\t')[1] for line in trace.read_text().splitlines() if line.startswith(name+'\t'))
    assert {'cli_entry_inside','cli_import_ids','cli_read_entry_source','cli_read_relative'}<=calls.keys(),calls
    evidence['rungs']['3'][-1].update(test=name,entries=dict(calls))
    print(name,calls)
