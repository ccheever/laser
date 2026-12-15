"""Observe tree-only transitions from the pinned reuse test inputs."""
from pathlib import Path
from run import RUST,run

def observe(flags,out):
    tests=(RUST/"layout/api/tests/reuse.rs").read_text()
    prefix=tests.split("#[test]\nfn ordinary_sibling")[0]
    lines=[]
    for line in prefix.splitlines():
        if line.startswith("#[test]"): continue
        if line.startswith("fn ") and line.endswith("() {"):
            lines.append(line.split("(")[0][3:]+"();")
    assert len(lines)==2
    probes=[
        ("let arena = FragmentArena::default();", "tree.epoch(left).0, tree.epoch(right).0, tree.epoch(root).0"),
        ("assert_eq!(tree.epoch(left), sibling_epoch);", "tree.epoch(root).0,tree.epoch(left).0,tree.epoch(right).0"),
        ("assert_eq!(tree.deps(root).calc, [0, 2]);", "tree.deps(root).calc[0],tree.deps(root).calc[1]"),
        ("assert_eq!(tree.deps(root).percentage, [1, 0]);", "tree.deps(root).percentage[0],tree.deps(root).percentage[1]"),
        ("assert_eq!(tree.deps(root).viewport, 1);", "tree.deps(parent).viewport,tree.deps(root).viewport"),
        ("assert!(!tree.contains(b));", "tree.deps(root).viewport,b.index,b.generation,reused.index,reused.generation,tree.contains(b) as u32"),
    ]
    for anchor,expr in probes:
        assert prefix.count(anchor)==1
        fmt=" ".join(["{}"]*len(expr.split(",")))
        prefix=prefix.replace(anchor, 'println!("'+fmt+'",'+expr+'); '+anchor)
    src=out/"tree_inputs.rs"
    src.write_text(prefix.replace("#[test]","")+"\nfn main(){"+ "".join(lines)+"}\n")
    run("rustc",*flags,src,"-o",out/"tree_inputs",cwd=RUST)
    return run(out/"tree_inputs",capture=True)
