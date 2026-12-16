"""Harvest the exact two styled test setups and trace their unmodified library."""
from pathlib import Path
import json, os, subprocess, sys

here=Path(__file__).resolve().parent
work=Path(os.environ["TMPDIR"])
tree=work/"ref"

def source():
    tests=(tree/"apple/tests/styled.rs").read_text()
    first=tests.split("fn every_run_reaches_the_c_callback() {")[1].split("assert_eq!(")[0]
    second=tests.split("fn intrinsic_offers_survive_the_styled_callback() {")[1]
    setup=second.split("let actual =")[0]
    cases=second[second.index("    for white"):]
    fixtures="{"+first+"observe(&request); }\n{"+setup+"observe(&request); let _=expected; };\n"+cases
    return ((here/"capture.rs").read_text().replace("// STYLED_FIXTURES",fixtures)+
            (here/"adapter/input.rs").read_text())

def capture():
    program=tree/"apple/examples/trace_text.rs"
    program.parent.mkdir(exist_ok=True)
    program.write_text(source())
    args=["cargo","run","--offline","--locked","-p","exact-apple-session","--example","trace_text"]
    data=subprocess.check_output(args,cwd=tree,text=True)
    cases=[]
    for part in data.split("END\n"):
        if not part.strip():continue
        rows=[json.loads(s) for s in part.strip().splitlines()]
        cases.append(dict(offer=rows[0],runs=list(zip(rows[1:-2:2],rows[2:-2:2])),strut=rows[-2],answer=rows[-1]))
    output=''.join(json.dumps(row,separators=(',',':'))+'\n' for row in cases)
    path=here/"styled.jsonl"
    if 'refresh' in sys.argv:path.write_text(output)
    assert path.read_text()==output
    return cases

if __name__=="__main__": print(len(capture()))

def cache_capture():
    src=Path(os.environ['RUST_TREE'])
    program=tree/'apple/examples/trace_cache.rs'
    program.parent.mkdir(exist_ok=True)
    original=(src/'apple/src/mac_text.rs').read_text()
    program.write_text('''use exact_apple_session::plan_has_list;
use exact_schema::{TextStyle, Paragraph, AxisOffer};
const LINKS: exact_core_plan::Links=exact_core_link::dynamic_images(exact_core_plan::StyleColumn::Web);
fn main(){mac::trace();}
mod mac {
'''+original+(here/'cache.rs').read_text().replace('fn trace()', 'pub fn trace()')+'}\n'+(here/'adapter/input.rs').read_text())
    data=subprocess.check_output(['cargo','run','--offline','--locked','-p','exact-apple-session','--example','trace_cache'],cwd=tree,text=True)
    path=here/'cache.txt'
    if 'refresh' in sys.argv:path.write_text(data)
    assert path.read_text()==data
    return data.count('\n[')
