from pathlib import Path
from metric_overlay import expose, here


def trim(work,record):
    src=work/"layout/block/src"
    if record:
        expose(work)
        with (src/"geometry.rs").open("a") as dst:
            dst.write("\n"+(here/"adapter/sizing.rs").read_text())
    p=src/"margin_trim.rs"
    s=p.read_text()
    start=s.index("{",s.index("pub fn resolve("))+1
    end=s.index("\n    }",start)
    if record:
        head="let mut rows=vec![lb_trim_input(tree,container,[0;3])]; let outcome=(||{"
        tail="})();lb_trim_record(self as u32,rows,&outcome);outcome"
        s=s[:start]+head+s[start:end]+tail+s[end:]
        s=s.replace("&mut margins)?","&mut margins,&mut rows)?")
        s=s.replace("margins: &mut Vec<(NodeKey, usize)>,","margins: &mut Vec<(NodeKey, usize)>,rows:&mut Vec<Vec<u8>>,")
        s=s.replace("let info = tree.node_info(node);","""
        let ordinal=if end {level.children.len()} else {tree.children(level.node).len()-1-level.children.len()};
        rows.push(lb_trim_input(tree,node,[level.node.index,level.node.generation,ordinal as u32]));
        let info = tree.node_info(node);""")
        s+=(here/"trim_record.rs").read_text()
    else:
        s=s[:start]+"\n"+(here/"adapter/trim.rs").read_text()+"    }\n}\n"
        s=s[s.index("use alloc::"):]
    p.write_text(s+"\n"+(here/"adapter/trim_input.rs").read_text())
