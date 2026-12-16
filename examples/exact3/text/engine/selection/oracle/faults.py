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
            file.write_bytes(before+cases.encode())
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
