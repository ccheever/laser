"""Replay requests across producer boundaries on the complete joined entry."""
from collections import defaultdict
import json
from pathlib import Path
import struct

from projection import projections
from session import fixtures, private_names
from seams import selection
from laser_tests import laser_test
from run import OUT


def tree_journal():
    # The producer's rollback fixture uses the flat reference signature.
    # The session journal borrows the same heap for editing during rewind.
    rollback=selection("tree/oracle/rollback.lsrk",
                       "la_tree_fixture_drain","la_tree_fixture_dump","la_tree_fixture_rollback",
                       "test_la_tree_rollback_one","test_la_tree_rollback_full")
    rollback=rollback.replace("la_simple_tree_restore_children(edit m:, h:,",
                              "la_simple_tree_restore_children(edit m:, edit h:,")
    return "\n".join([
        selection("tree/oracle/trace.lsrk","la_tree_fixture_width"),
        rollback,
        selection("tree/oracle/limits.lsrk","la_tree_fixture_generation","test_la_tree_exhaustion"),
        selection("tree/oracle/session.lsrk","test_la_tree_saved_row","test_la_tree_removed_pages",
                  "test_la_tree_node_journal")])


def check(wire, combined):
    cases=defaultdict(list)
    counts={"host":0,"forward":0}
    for row in struct.iter_unpack("<129I",wire.read_bytes()):
        tag=row[0]
        if tag==12:
            # Omit all precomputed replies and the independent call trace.
            # The standalone replay checks that trace in full.
            assert row[64]>=23
            inputs,outputs=43,23
            counts["host"]+=1
        elif tag==11:
            inputs,outputs=38,row[64]
            assert outputs in (3,9)
            counts["forward"]+=1
        else:
            continue
        words=row[:inputs]+row[65:65+outputs]
        cases[inputs,outputs].append(struct.pack(f"<{len(words)}I",*words))
    assert all(counts.values())
    files=[OUT/"combined.lsrk",Path("oracle/probe.lsrk"),Path("oracle/adapter/root.lsrk"),Path("oracle/peers.lsrk"),Path("oracle/projection.lsrk")]
    source=[p.read_text() for p in files]+[fixtures()]
    journal=tree_journal()
    journal_tests=journal.count("pub fn test_la_tree_")
    assert journal_tests==6
    source.append(journal)
    private=len(private_names())
    pairs,projection_batches,projection_tests=projections()
    source.append(projection_tests)
    batches=0
    for (inputs,outputs),rows in cases.items():
        for start in range(0,len(rows),64):
            data=b"".join(rows[start:start+64])
            literal="".join(f"\\x{b:02x}" for b in data)
            source.append(f'fn test_la_peers_{batches}() -> u32:\n\tfacets no_gc, fuel\n'
                          f'\treturn la_peer_replay(data: b"{literal}", inputs: {inputs}, outputs: {outputs})\n')
            batches+=1
    path=OUT/"peers.lsrk"
    path.write_text("\n".join(source))
    result=laser_test(path)
    assert result["ok"] and result["passed"]==batches+private+projection_batches+journal_tests and result["failed"]==0,result
    assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    combined["calls"]={**counts,"batches":batches,"tree_journal_tests":journal_tests,"private_session_tests":private,
                       "projection_pairs":pairs,"projection_batches":projection_batches,"arms":result["arms"]}
    combined["commands"].append("laser test peers.lsrk --target=native64 --native-timeout-ms 3600000 --json")
    print("joined replay",combined["calls"],flush=True)


if __name__=="__main__":
    check(OUT/"cases.bin",{"commands":[]})
