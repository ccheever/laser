"""Restore pinned function bodies only in the instrumented test build."""
from collections import defaultdict
from contextlib import contextmanager
import os
from pathlib import Path
import re

# Each binding can be reached through more than one original method.
# The generated list must account for every host edit binding.
BODIES={
    "style": {
        "styled":"style revision offer complete refusal",
        "shift_selection":"shift",
        "edit_style":"select",
        "style_selection":"read",
        "protocol_refusal":"refusal",
    },
    "undo": {
        "saved":"saved",
        "style":"splice",
        "design":"design path splice",
        "argument_splice":"argument saved",
        "undo_head":"head",
        "undo":"inverse expect splice offer complete refusal",
        "source_moved":"refusal",
        "nothing_to_undo":"refusal",
        "undo_with":"undo shift",
    },
}


def body(s,name):
    m=re.search(r"^( *)(?:pub\(\w+\) )?fn "+name+r"\(",s,re.M)
    assert m,name
    start=s.index("{",m.end())+1
    end=s.index("\n"+m[1]+"}",start)
    return start,s[start:end]


@contextmanager
def controls(tree,names):
    root=Path("session/src/hosts")
    files={}
    covered=defaultdict(list)
    try:
        for module,entries in BODIES.items():
            path=root/(module+".rs")
            rust=(Path(os.environ["RUST_TREE"])/path).read_text()
            dest=tree/path
            files[dest]=s=dest.read_text()
            for name,tags in entries.items():
                at,_=body(s,name)
                _,original=body(rust,name)
                choices=[]
                for tag in tags.split():
                    symbol="ses_host_"+tag
                    covered[symbol].append(module+"::"+name)
                    choices.append('"'+symbol+'"')
                branch=('\n        if matches!(std::env::var("SES_ORIGINAL").as_deref(),Ok('
                        +' | '.join(choices)+')) {\n            return {'+original+'\n            };\n        }')
                s=s[:at]+branch+s[at:]
            if module=="undo":
                first=rust.index("    fn new(file:")
                last=rust.index("\n}",first)
                s+="\nimpl SavedSplice {\n"+rust[first:last]+"\n}\n"
            dest.write_text(s)
        assert set(covered)==set(names),(set(names)-covered.keys(),covered.keys()-set(names))
        yield dict(covered)
    finally:
        for path,text in files.items():
            path.write_text(text)
