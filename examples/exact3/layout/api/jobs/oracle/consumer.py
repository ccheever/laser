"""Stage the lead's published siblings verbatim in the compiler output directory."""
import hashlib
import re
from pathlib import Path


def load(api, out, files):
    if "view.lsrk" in files and "storage.lsrk" not in files:
        files=["storage.lsrk"]+files
    imports = {}
    body = []
    for file in files:
        for line in Path(file).read_text().splitlines():
            if line.startswith('from "'):
                prefix, names = line.split(" import ")
                imports.setdefault(prefix, set()).update(names.split(", "))
            else:
                body.append(line)
    if "storage.lsrk" in files and "driver.lsrk" in files:
        for path in ["retire","loans","accepted","counters"]:
            body.append((api/"core"/(path+".lsrk")).read_text())
    selected=[]
    if "view.lsrk" in files:
        body.append((api/"observe/index.lsrk").read_text().split("const LA_OBS_MAX")[0])
    if "storage.lsrk" in files:
        for path in ["core/radix","core/dense","core/slots","leaf/memo"]:
            body.append((api/(path+".lsrk")).read_text())
        selected.extend([
            ("core/host",("la_leaf_metrics_fixed",)),
            ("graph/lifetime",("LA_GRAPH_NONE","la_graph_pair")),
            ("graph/cache",("la_graph_match","LaGraphHit","la_node_cache_lookup","la_pages_cache_for")),
            ("graph/values",("LA_NO_LEAF_UNIT","la_leaf_memo_empty")),
            ("leaf/metrics",("LaLeafReply","la_leaf_fixed_pair"))])
    if "lifecycle.lsrk" in files:
        selected.extend([
            ("jobs/dispatch",("la_job_begin_diff",)),
            ("scene/receipt",("LA_SCENE_NONE","LaReceiptDiffJob","la_receipt_diff_job_new",
                              "la_receipt_diff_job_keep","la_receipt_diff_job_kept","la_receipt_diff_job_drop",
                              "la_scene_job_read","la_scene_job_write","la_scene_job")),
            ("graph/values",("la_graph_bit",))
        ])
    for path,names in selected:
        producer=(api/(path+".lsrk")).read_text()
        for name in names:
            block,=re.findall(r"^(?:pub fn|fn|const|record) "+name+r"\b[^\n]*\n(?:\t[^\n]*\n)*",producer,re.M)
            body.append(block)
    hashes = {}
    pending = [p.split('"')[1] for p in imports]
    while pending:
        name = pending.pop()
        if name in hashes:
            continue
        data = (api / "shared" / name).read_bytes()
        (out / name).write_bytes(data)
        hashes[name] = hashlib.sha256(data).hexdigest()
        pending.extend(re.findall(r'^from "([^"]+)" import ', data.decode(), re.M))
    header = [p+" import "+", ".join(sorted(names)) for p,names in imports.items()]
    return "\n".join(header+body)+"\n", hashes
