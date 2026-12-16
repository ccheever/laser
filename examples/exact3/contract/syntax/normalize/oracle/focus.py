"""Small single-module join for parity, ABI and mutation tests."""
from pathlib import Path
import re,sys
src=Path(sys.argv[1]).resolve()
syntax=Path(__file__).resolve().parents[2] if len(sys.argv)==2 else Path(sys.argv[2])
def read(name):return (syntax/name).read_text()
store=read("tree/store.lsrk")
s=read("shared.lsrk")+read("tree/schema.lsrk")
s+=store[:store.index('fn cs_tree_text(')]+store[store.index('fn cs_tree_list('):]
v=read("tree/vnext.lsrk")
s+=re.search(r'^pub fn cs_match_pattern_bindings\(.*?\n\n',v,re.M|re.S)[0]
s+=re.search(r'^const CS_STYLE_LIST_ATTR.*\n',v,re.M)[0]
s+=re.search(r"^fn cs_walk_len\(.*?\n\n",read("walk/walk.lsrk"),re.M|re.S)[0]
s+=''.join((src/name).read_text() for name in (src/'sources.txt').read_text().split())
Path('norm.lsrk').write_text(s)
