from pathlib import Path
import os,re,json
def ids():
    src=Path(os.environ['RUST_TREE'])/'contract/syntax/src'
    words=sorted(set(w for p in src.rglob("*.rs") for w in re.findall(r'"([a-z][a-z0-9-]+)"',p.read_text())))
    return "fn static_id(s:&str)->&'static str{match s{"+''.join(f'"{w}"=>"{w}",' for w in words)+'_=>panic!("unknown id {s}")}}'
