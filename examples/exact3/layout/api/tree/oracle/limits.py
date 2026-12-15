"""Small boundary suite, including a committed public mutation trace."""
import json, os
from pathlib import Path
import run_tree as tree
from fixtures import trace

source=tree.implementation()
vector=next(s for s in Path("oracle/answers.txt").read_text().splitlines() if s.startswith("tree "))
extra=Path("oracle/limits.lsrk").read_text()
services=["graph/lifetime.lsrk","txn/rollback.lsrk","txn/incremental.lsrk","txn/fields.lsrk","txn/restore.lsrk"]
peer=(tree.api/"txn/oracle/tree.lsrk").read_text()
peer_count=peer.count("pub fn test_la_txn_")
assert peer_count>=4 and "pub fn test_la_txn_restore_guard(" in peer
replay="\n".join([source,Path("oracle/trace.lsrk").read_text(),trace(vector),extra,
                  *((tree.api/p).read_text() for p in services),
                  Path("oracle/journal.lsrk").read_text(),peer])
(tree.out/"limits.lsrk").write_text(replay)
result=json.loads(tree.run(tree.laser,"test","limits.lsrk","--json"))
assert result["ok"] and result["passed"]==replay.count("pub fn test_la_") and len(result["arms"])==3
print("Limits and public trace",result,flush=True)
if not os.environ.get("KMUTATE_ROOT"):
    path=tree.out/"evidence.json"
    data=json.loads((tree.out/"main.json").read_text())
    assert data["compiler_sha256"]==tree.digest()
    assert (tree.out/"owner.lsrk").read_text()==source
    data["limits"]={k:result[k] for k in ["passed","failed","arms"]}
    data["limits"]["repeated"]=1
    data["limits"]["txn_peer_tests"]=peer_count
    data["limits"]["command"]=tree.evidence["commands"][0]
    from reach import measure
    data["direct_replay"]=measure()
    assert not data["direct_replay"]["absent"],data["direct_replay"]
    data["direct_replay"]["commands"]=tree.evidence["commands"][1:]
    assert data["compiler_sha256"]==tree.digest()
    report=json.dumps(data,indent=2)+"\n"
    path.write_text(report)
    # The lead removes the old report from a disposable group copy.
    # Never overwrite an existing report in a checkout.
    if not Path("evidence.json").exists():
        with Path("evidence.json").open("x") as fresh:
            fresh.write(report)
