"""Small boundary suite, including a committed public mutation trace."""
import json, os, re
from pathlib import Path
import run_tree as tree
from fixtures import trace

source=tree.implementation()
vector=next(s for s in Path("oracle/answers.txt").read_text().splitlines() if s.startswith("tree "))
extra=Path("oracle/limits.lsrk").read_text()
services=["graph/lifetime.lsrk","txn/rollback.lsrk","txn/incremental.lsrk","txn/fields.lsrk","txn/restore.lsrk"]
if not os.environ.get("TREE_PORTABLE"): services=services[2:]
peer=(tree.api/"txn/oracle/tree.lsrk").read_text()
peer_count=peer.count("pub fn test_la_txn_")
assert peer_count>=4 and "pub fn test_la_txn_restore_guard(" in peer
replay="\n".join([source,Path("oracle/trace.lsrk").read_text(),trace(vector),extra,
                  *(tree.session_calls((tree.api/p).read_text()) for p in services),
                  Path("oracle/journal.lsrk").read_text(),peer])
(tree.out/"limits.lsrk").write_text(replay)
result=tree.test_entry("limits.lsrk")
assert result["ok"] and result["passed"]==replay.count("pub fn test_la_") and len(result["arms"])==3
print("Limits and public trace",result,flush=True)
if not os.environ.get("KMUTATE_ROOT"):
    path=tree.out/"evidence.json"
    data=json.loads((tree.out/"main.json").read_text())
    assert data["compiler_sha256"]==tree.digest()
    assert (tree.out/"owner.lsrk").read_text()==source
    data["limits"]={k:result[k] for k in ["passed","failed","arms"]}
    main_names=set(re.findall(r"^pub fn (test_la_\w+)\(",(tree.out/"replay.lsrk").read_text(),re.M))
    limit_names={case["name"] for case in result["entries"][0]["tests"]}
    assert len(main_names)==data["rung2"]["passed"] and len(limit_names)==result["passed"]
    data["limits"]["repeated"]=len(main_names & limit_names)
    data["limits"]["txn_peer_tests"]=peer_count
    data["limits"]["command"]=tree.evidence["commands"][0]
    # Regenerate the non-ASCII property using the oracle toolchain.
    # unicode.rs independently compares the writer on every scalar.
    tree.run("rustc","--edition=2024",tree.here/"oracle/escape_table.rs","-o",tree.out/"escape_table",cwd=tree.rust)
    table=tree.run("./escape_table")
    assert table.strip() and Path("state.lsrk").read_text().count(table)==1
    data["limits"]["escape_table"]={"commands":tree.evidence["commands"][1:],
        "sha256":tree.hashlib.sha256(table.encode()).hexdigest(),"transitions":table.count("\\x")//4-1}
    from reach import measure
    first=len(tree.evidence["commands"])
    data["direct_replay"]=measure()
    assert not data["direct_replay"]["absent"],data["direct_replay"]
    data["direct_replay"]["commands"]=tree.evidence["commands"][first:]
    assert data["compiler_sha256"]==tree.digest()
    from receipts import verify
    first=len(tree.evidence["commands"])
    data["sweeps"]=verify()
    data["sweeps"]["commands"]=tree.evidence["commands"][first:]
    report=json.dumps(data,indent=2)+"\n"
    path.write_text(report)
    # The lead removes the old report from a disposable group copy.
    # Never overwrite an existing report in a checkout.
    if not Path("evidence.json").exists():
        with Path("evidence.json").open("x") as fresh:
            fresh.write(report)
