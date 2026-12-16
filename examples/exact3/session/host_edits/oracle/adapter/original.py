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
        "styled":"style revision offer complete refusal scan write",
        "shift_selection":"shift",
        "edit_style":"select",
        "style_selection":"read",
        "protocol_refusal":"refusal write",
    },
    "undo": {
        "saved":"saved",
        "style":"splice saved_link hash write",
        "argument":"saved_link",
        "design":"design path splice saved_link scan hash write",
        "argument_splice":"visit saved",
        "undo_head":"head",
        "undo":"inverse expect splice offer complete refusal saved_link scan write window hash",
        "source_moved":"refusal write",
        "nothing_to_undo":"refusal write",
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
            if module=="style":
                s=s.replace("size>PAGE }", 'size>PAGE || std::env::var_os("SES_PAGES").is_some() }')
            for name,tags in entries.items():
                at,_=body(s,name)
                _,original=body(rust,name)
                choices=[]
                for tag in tags.split():
                    symbol="ses_host_"+tag
                    covered[symbol].append(module+"::"+name)
                    choices.append('"'+symbol+'"')
                site='std::env::var("SES_SITE").as_deref()==Ok("'+module+'::'+name+'")'
                branch=('\n        if '+site+' || matches!(std::env::var("SES_ORIGINAL").as_deref(),Ok('
                        +' | '.join(choices)+')) {\n            return {'+original+'\n            };\n        }')
                s=s[:at]+branch+s[at:]
            if module=="undo":
                first=rust.index("    fn new(file:")
                last=rust.index("\n}",first)
                s+="\nimpl SavedSplice {\n"+rust[first:last]+"\n}\n"
                # Test-only mirrors expose the original field names to the
                # restored bodies. Production has just the generated link.
                s=s.replace("    link: k::SesHostLink,", "    link: k::SesHostLink,\n    undid: Option<usize>, argument: bool,")
                s=s.replace("after_sha256:digest.into()}, link:", "after_sha256:digest.into()}, undid:None, argument:false, link:")
                s=s.replace("            undid: None,","            link: k::SesHostLink::default(), undid: None,")
                s=s.replace("self.link = k::ses_host_saved_link(0,true).unwrap();","self.argument=true; self.link=k::ses_host_saved_link(0,true).unwrap();")
                s=s.replace("self.argument = true;", "self.argument=true; self.link.argument=1;")
                s=s.replace("inverse.link = k::ses_host_saved_link", "inverse.undid=Some(index); inverse.link = k::ses_host_saved_link")
                s=s.replace("inverse.undid = Some(index);", "inverse.undid=Some(index); inverse.link.inverse=index as u64+1;")
            dest.write_text(s)
        assert set(covered)==set(names),(set(names)-covered.keys(),covered.keys()-set(names))
        yield dict(covered)
    finally:
        for path,text in files.items():
            path.write_text(text)
