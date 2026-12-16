"""Check which bodies remain verbatim in the pinned Rust edit modules."""
from collections import Counter
import re
from pathlib import Path


# These construct an ABI argument, extract a returned string or forward
# to a method in the same adapter. No branch selecting an edit is here.
forwarders={
    "edit.rs": ("from", "byte_range", "check", "check_in_capture", "locate_in",
                "locate_in_capture_with_design", "locate_in_capture",
                "locate_in_with_design", "locate_at_with_design", "locate_at",
                "mapped", "mapped_source", "commit"),
    "edit_stage.rs": ("from", "stage"),
    "edit_component.rs": (),
}


def bodies(text):
    # The pinned modules have one closing brace at the declaration's
    # indentation. Keep the signature so repeated names stay distinct.
    lines=text.splitlines()
    for i,line in enumerate(lines):
        match=re.match(r"^(\s*)(?:pub(?:\([^)]*\))? )?fn (\w+)",line)
        if match:
            j=lines.index(match[1]+"}",i+1)
            yield match[2],tuple(lines[i:j+1])


def audit(original,installed):
    result={}
    entries=set()
    for module,allowed in forwarders.items():
        before,marker,tests=(original/module).read_text().partition("#[cfg(test)]")
        after,m,linked=(installed/module).read_text().partition("#[cfg(test)]")
        assert (marker,tests)==(m,linked),module
        stock=list(bodies(before))
        same=Counter(stock)&Counter(bodies(after))
        keep=Counter(name for name,body in same.elements())
        assert keep==Counter(allowed),(module,keep)
        calls=set(re.findall(r"\bk::(ses_edit_\w+)",after))
        assert calls,module
        entries.update(calls)
        result[module]=dict(stock=len(stock),forwarders=sorted(keep.elements()),calls=sorted(calls))
    assert (original/"edit_tests.rs").read_bytes()==(installed/"edit_tests.rs").read_bytes()
    adapter="\n".join(path.read_text() for path in Path("oracle/adapter").glob("*.rs"))
    expected=set(re.findall(r"\bk::(ses_edit_\w+)",adapter))
    assert entries==expected,entries^expected
    return dict(modules=result,bindings=len(entries))
