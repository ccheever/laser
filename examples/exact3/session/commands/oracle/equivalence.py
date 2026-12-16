"""Allow only reviewed, equivalent mutations of the exact source bodies."""
import csv,hashlib
from pathlib import Path

def equivalents(changes):
    found=[]
    for name in changes:
        path=Path(changes[name]["command"][-1])
        for r in csv.DictReader(path.open(),delimiter="\t"):
            if r["result"]=="refused": continue
            if name=="clock.lsrk":
                assert (r["file"],r["line"],r["was"],r["became"],r["source"])==(
                    "clock.lsrk","8","+","-","if now!=now: return now+now"),r
                assert hashlib.sha256(Path(name).read_bytes()).hexdigest()=="93d9121bbb1bc584bf012528f0f0262e94189afd92c6a6fb7078d92c25b30283"
                found.append(dict(fault=r,reason="Both operands are the same NaN on this branch. Adding or subtracting quiets the same payload. The native signaling payload test passes both operations."))
                continue
            assert (r["file"],r["line"],r["was"],r["became"],r["source"])==(
                "rows.lsrk","112","<","<=","if m<0: return m"),r
            for src,digest in [
                ("rows.lsrk","a42b2a80bd85ecdb85c6f2a8da18d60c7371b42a9cddc3046d8b082b996bbb74"),
                ("reporting.lsrk","356eb44d8e5ba913fa7662428cae171544d4414605aa10ae5f81f03b0a68bf10")]:
                assert hashlib.sha256(Path(src).read_bytes()).hexdigest()==digest
            found.append(dict(fault=r,reason="A positive message selected an existing finding. The same index and counters with loss=true return a nonempty literal or a negative buffer error. m cannot be zero."))
    return found
