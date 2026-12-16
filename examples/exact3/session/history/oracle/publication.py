"""The same gate that accepts matching stock failures must reject a different failure."""
from copy import deepcopy
from pathlib import Path
import tempfile


CONTROLS = ["failure_name", "binding", "case"]


def negative_controls(data, publish):
    rejected=[]
    with tempfile.TemporaryDirectory() as tmp:
        dest=Path(tmp)/"evidence.json"
        dest.write_text("prior")
        for change in CONTROLS:
            bad=deepcopy(data)
            # Give the copy all other required metadata. A rejection must
            # be attributable to the single changed observation below.
            bad["publication_controls"]=CONTROLS.copy()
            section=bad["rung3"]
            if change=="failure_name":
                section["exact-session"]["cases_failed"][:1]=["fabricated failure"]
            elif change=="binding":
                section["exact-session-host-engine"]["bindings"]=[]
            else:
                section["individual"].popitem()
            try:
                publish(bad,dest)
            except AssertionError:
                assert dest.read_text()=="prior"
                rejected.append(change)
            else:
                raise AssertionError(change)
    return rejected
