"""Seed each forwarding entry in turn, stopping at build admission."""
from pathlib import Path
import os
import re
import subprocess
import sys

# Helpers split from a stock method, or shared by several stock methods.
# Those routes need the original representation as well as the method.
families={
    "project":"select", "encode":"encode_v3", "render":"rust",
    "select_k":"select_linear", "k_pairs":"collect_inner",
    "published":"apply_inner", "membership":"generations",
    "scene_runtime_mask":"table_bit","contains_key":"origin",
}

def stock_source(name):
    if name.startswith("forward_"):
        file=name.removeprefix("forward_")
        path=next(Path("stock-target/debug/build/exact-scene").glob("*/out/"+file))
    else:
        path=Path(os.environ["RUST_TREE"])/"scene"/name.replace("read_core.rs","read.rs")
    return path.read_text()

def method(text,entry):
    # Match closing braces at the declaration's indent. Generated Rust
    # contains unmatched brace characters inside string literals.
    m=re.search(r"^([ \t]*)(?:pub(?:\(\w+\))? )?(?:const )?fn "+entry+r"\b(?:(?!;[ \t]*\n)[^{])*\{",text,re.M)
    assert m,entry
    opening=m.end()-1
    line=text[opening:text.index("\n",opening)]
    if line.rstrip().endswith("}"):
        end=opening+len(line.rstrip())
    else:
        close=re.search("^"+m[1]+r"}[ \t]*$",text[opening:],re.M)
        assert close,entry
        end=opening+close.end()
    return m.start(),opening,end

def controls(root,files,call):
    driver=Path(__file__).with_name("calls.py")
    def build():
        return subprocess.run([sys.executable,driver,"admit"],capture_output=True,text=True)
    assert build().returncode==0
    count=0
    for name,body in files.items():
        stock=stock_source(name)
        path=root/name
        for match in call.finditer(body):
            entry=re.findall(r"\bfn (\w+)",body[:match.start()])[-1]
            first,opening,last=method(body,entry)
            assert opening<match.start()<last,(name,entry)
            original=families.get(entry,entry)
            a,b,c=method(stock,original)
            # Restore stock support types and helpers for methods that
            # have no freestanding counterpart in the overlay.
            if entry in families or name.endswith("entry_index.rs") or name.endswith("pixel_grid.rs"):
                changed=stock
            else:
                changed=body[:first]+stock[a:c]+body[last:]
            # Independently try keeping the entire K call path but
            # discarding its result in favour of the stock method body.
            discard=body[:opening+1]+"\nlet _ = (|| "+body[opening:last]+")();\n"+stock[b+1:c]+body[last:]
            try:
                for candidate in (changed,discard):
                    path.write_text(candidate)
                    refusal=build()
                    assert refusal.returncode==23 and refusal.stderr.strip()=="changed forwarding body "+name,(name,entry,refusal)
            finally:
                path.write_text(body)
            count+=1
            print("rejected stock and discard",name,entry,match[1],flush=True)
    assert build().returncode==0
    return count
