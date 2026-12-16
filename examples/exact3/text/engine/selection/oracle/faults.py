"""Drive private adapters that have no caller in the stock suites."""
import hashlib
import os
from pathlib import Path
from workspace import scratch

def check(run,commands,staged,flags):
    folder=Path(__file__).parent
    # Real hidden-piece and selection-extension answers on prepared runs.
    probe=(folder/"hyphens.rs").read_text().split("for direction in ",1)[1]
    cases='''\n#[test]
fn selection_private() {
    let mut data=Vec::<u32>::new();
    let mut emit=|row:&[u32]|data.extend_from_slice(row);
    for direction in '''+probe+(folder/'private.rs').read_text()+'''
    std::fs::write("selection.data",format!("{data:?}")).unwrap();
}
'''
    (scratch/'private.rs').write_text(cases)
    answers=[]
    for root in [scratch/"stock",staged]:
        file=root/"text/engine/src/lines/hyphen.rs"
        before=file.read_bytes()
        try:
            private=cases
            if root==staged:
                # The host guard must reject, never truncate, an index
                # beyond the binding even when its low word is zero.
                boundary="""
    let last=selection_index(u32::MAX as usize);
    let at=engine_k::te_selection_seek(last,last).unwrap();
    assert_eq!((at.high,at.index),(u32::MAX,u32::MAX/2));
    assert!(std::panic::catch_unwind(||selection_index(last as usize+1)).is_err());
"""
                private=private.replace("fn selection_private() {","fn selection_private() {"+boundary)
            file.write_bytes(before+private.encode())
            env=dict(os.environ,**(flags if root==staged else {}))
            log=run("cargo","test","--offline","--locked","-p","exact-text","--lib","selection_private",cwd=root,env=env)
            assert "1 passed" in log
            answers.append((root/"text/engine/selection.data").read_bytes())
        finally:
            file.write_bytes(before)
    assert answers[0]==answers[1] and len(answers[0])>2
    assert (scratch/"called/te_hidden_piece").is_file()
    assert (scratch/"called/te_selection_pair").is_file()
    return dict(private_sha256=hashlib.sha256(answers[0]).hexdigest())
