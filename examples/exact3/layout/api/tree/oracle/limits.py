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
assert result["ok"] and result["passed"]==3+peer_count and len(result["arms"])==3
print("Limits and public trace",result,flush=True)
if not os.environ.get("KMUTATE_ROOT"):
    path=Path("evidence.json")
    data=json.loads(path.read_text())
    assert data["compiler_sha256"]==tree.run("sha256sum",tree.laser).split()[0]
    assert (tree.out/"tree.lsrk").read_text()==source
    data["limits"]={k:result[k] for k in ["passed","failed","arms"]}
    data["limits"]["repeated"]=1
    data["limits"]["txn_peer_tests"]=peer_count
    data["limits"]["command"]=tree.evidence["commands"][0]
    path.write_text(json.dumps(data,indent=2)+"\n")
