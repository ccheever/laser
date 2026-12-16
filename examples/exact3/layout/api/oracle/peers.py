"""Replay requests across producer boundaries on the complete joined entry."""
from collections import Counter, defaultdict
import hashlib
import json
import lzma
from pathlib import Path
import struct

from projection import projections
from session import fixtures, private_names
from seams import selection
from laser_tests import laser_test
from run import OUT, run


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


def scene_replay(combined):
    # Reuse the producer's driver on the whole crate. Preserve wide integer
    # words as decimal strings through JSON.parse before conversion to BigInt.
    raw=lzma.decompress(Path("scene/oracle/vectors.xz").read_bytes())
    vectors=json.loads(raw,parse_int=lambda n: n if len(n)>=16 else int(n))
    counts=Counter(row[0] for row in vectors)
    expected={"canonical":counts[0],"receipts":counts[1],"lines":counts[2]}
    inputs=OUT/"scene-input.json"
    inputs.write_text(json.dumps(vectors,separators=(",",":")))
    checked=int(run("node","scene/oracle/wasm.mjs",OUT/"combined.wasm",inputs,capture=True))
    assert all(expected.values()) and checked==sum(expected.values()),(checked,expected)
    combined["scene"]={**expected,"checked":checked,"sha256":hashlib.sha256(raw).hexdigest()}
    combined["commands"].append("node scene/oracle/wasm.mjs combined.wasm scene-input.json")
    print("joined wasm32 scene",combined["scene"],flush=True)


def check(wire, combined):
    scene_replay(combined)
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
    # The producer's wide frame and anonymous style projection use the
    # actual child cursor and shared style constructor in the linked entry.
    windows="\n".join([
        selection("tree/oracle/children.lsrk","test_la_tree_frame_limits","test_la_tree_anonymous_fields"),
        selection("tree/oracle/regressions.lsrk","test_la_tree_frame_spare")])
    window_tests=windows.count("pub fn test_la_tree_")
    assert window_tests==3
    source.append(windows)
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
    expected=batches+private+projection_batches+journal_tests+window_tests
    assert result["ok"] and result["passed"]==expected and result["failed"]==0,result
    assert set(result["arms"])=={"native-o3","native-asan-ubsan","pilot"}
    combined["calls"]={**counts,"batches":batches,"tree_journal_tests":journal_tests,
                       "tree_window_tests":window_tests,"private_session_tests":private,
                       "projection_pairs":pairs,"projection_batches":projection_batches,"arms":result["arms"]}
    combined["commands"].append("laser test peers.lsrk --target=native64 --native-timeout-ms 3600000 --json")
    print("joined replay",combined["calls"],flush=True)


if __name__=="__main__":
    check(OUT/"cases.bin",{"commands":[]})
