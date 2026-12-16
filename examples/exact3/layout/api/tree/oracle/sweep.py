"""Fixed-vector stages for kmutate. Keep the actual source for each seeded change."""
import hashlib
import json
import os
import sys
from pathlib import Path
import run_tree as tree
from focused import focus

# All witnesses also run in the full replay or the limits suite.
CASES = {
    "tree.lsrk": "keyword_owner borrowed_views close_edges guards nan_subtree trace",
    "order.lsrk": "guards move_limit group_limit insert_limit shift_boundary sibling_loan pending_empty order_16 order_129 order_257",
    "bitmap.lsrk": "audited_edges sparse_insert wire_bits bitmap_append bitmap_polls order_16 order_65 order_129",
}

def sha(data):
    return hashlib.sha256(data).hexdigest()

def suite():
    return tree.replay_source(tree.implementation())+"\n"+Path("oracle/limits.lsrk").read_text()

def selected(src, name):
    if name not in CASES:
        # Discover relevant tests for another changed file by following
        # references from each test to the file's functions.
        import re
        functions=set(re.findall(r"^(?:pub )?fn (\w+)\(",Path(name).read_text(),re.M))
        names=[key for key in re.findall(r"^pub fn test_la_tree_(\w+)\(",src,re.M)
               if functions.intersection(re.findall(r"^(?:pub )?fn (\w+)\(",focus(src,[key]),re.M))]
        assert names, name
    else:
        names=CASES[name].split()
    return focus(src,names)

def inputs(src):
    paths = tree.sources.inputs + [tree.api/"shared"/n for n in tree.siblings()]
    paths += [tree.api/n for n in ("oracle/run.py","lengths/SOURCES","leaf/table.lsrk",
              "shared/ancestors_tests.lsrk","shared/style_debug_tests.lsrk")]
    paths += [tree.here/n for n in ("SOURCES","oracle/compiler-pin","oracle/audit.sh",
              "oracle/sweep.py","oracle/focused.py","oracle/fixtures.py","oracle/run_tree.py",
              "oracle/answers.txt")]
    paths += [p.resolve() for p in Path("oracle").glob("*.lsrk") if p.name!="journal.lsrk"]
    paths += [p.resolve() for p in Path("oracle/adapter").glob("*.lsrk")]
    return {**{str(p.relative_to(tree.api)):sha(p.read_bytes()) for p in paths},
            "joined":sha(src.encode()),"compiler":tree.pin.read_text().strip()}

if __name__=="__main__":
    stage=sys.argv[1]
    name=os.environ["TREE_FILE"]
    folder=Path(os.environ["TREE_AUDIT"])/(name+".runs")
    folder.mkdir(parents=True,exist_ok=True)
    data=Path(name).read_bytes()
    key=sha(data)
    (folder/key).write_bytes(data)
    replay=suite()
    body=selected(replay,name) if stage=="fast" else replay
    file=stage+".lsrk"
    (tree.out/file).write_text(body)
    entry={"file":key,"body":sha(body.encode()),"compiler":tree.digest(),"pin":tree.evidence["laser"]}
    (folder/(key+"."+stage)).write_text(json.dumps(entry))
    result=tree.test_entry(file)
    assert result["passed"]==body.count("pub fn test_la_")>0
    (folder/(key+"."+stage+".ok")).write_text(str(result["passed"]))
