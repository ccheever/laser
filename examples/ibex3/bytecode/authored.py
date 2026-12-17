"""@ref LLP 0046.044.008#revision — share one producer between solvers."""
from pathlib import Path
import os
import subprocess

from alternatives import HERE, edit, scheduled, FLAGS
from live import require


def include_trial(out, w, packed=False, adjacent=False):
    # Reuse the exact graph builder, Rust consumer and negative fixtures.
    # The only constructor is finish. Check acceptance against both ordinary
    # K validators, including the one expressed using the edge partition.
    code = (HERE/"writer_pairs.rs").read_text()
    producer = code[:code.index("fn writer_rust")]
    # Use the same safe Rust pass cap, dirty check and full traversal on
    # the live writer loan. Only substitute a slice-backed Graph type.
    solve = (HERE/"borrowed_pairs.rs").read_text()
    quick = solve[solve.index("    fn quick("):solve.index("fn open(")]
    quick = edit(quick, "fn quick(&self,", "fn same_rust(g:&Slices,")
    quick = edit(quick, "        let g = self.0;", "").rstrip()
    require(quick.endswith("}"),"Rust view scope")
    price = (HERE/"alternatives.rs").read_text().split("fn price(",1)[1]
    shared = (quick[:-1] + "\nfn price(" + price + "\n" + scheduled()).replace("&Graph","&Slices")
    require("fn wide(g:&Slices," in shared and "fn price(g: &Slices," in shared,"solver borrow")
    if packed:
        (w/"packed_pairs.rs").write_bytes((HERE/"packed_pairs.rs").read_bytes())
    if adjacent:
        for file in ["adjacent_rust.rs", "adjacent_pairs.rs"]:
            (w/file).write_bytes((HERE/file).read_bytes())
        shared = edit(shared, "price(g, limit, 2).0", "pass_cap(g, limit)")
        # @ref LLP 0047.010.002#revision — recompute all rows, keep
        # both first-pass writes and carry, suppress only later equal rows.
        if os.environ.get("LASER_ENTRY_FIELDS") in ("conditional", "compare_writes"):
            require((w/"authored.lsrm").read_bytes() == (HERE/"conditional.lsrm").read_bytes(),
                    "conditional K and Rust arms must travel together")
            shared = edit(shared, "            after[i] = bits;\n            incoming[i] = carry;",
                          """            if pass == 1 || after[i] != bits {
                after[i] = bits;
                incoming[i] = carry;
            }""")
    producer += shared
    fixtures = code[code.index("fn attempt("):code.index("fn verify_write(")]
    fixtures = edit(fixtures, "hinted::CheckedView::new", "super::hinted::CheckedView::new")
    (w/"producer.rs").write_text(producer+fixtures)
    out.write((HERE/"authored_pairs.rs").read_text())
    # These negatives must fail for the intended reason, after a positive
    # compile with a real method call. No native link is needed here.
    probe = """mod hinted {include!("hinted.rs");}
mod authored {use super::hinted::ffi;include!("authored.rs");}
fn probe(){
    let mut g=Vec::with_capacity(1);
    let mut e=Vec::new();
    let mut w=authored::CheckedWriter::new(&mut g,1,&mut e).unwrap();
    w.push_graph([0,0,0,0]).unwrap();
    let v=w.finish().unwrap();
    INSERT
    unsafe {v.enter(&[0;4],&[0;4],&mut [0;4],&mut [0;4],1).unwrap();}
}"""
    if packed or adjacent:
        probe=edit(probe,"v.enter(","v.enter_quick(")
        compact = """unsafe {v.enter_compact(&[0],&[0],&mut [0],&mut [0],1).unwrap();}
    INSERT"""
        probe=edit(probe, "INSERT", compact.replace("[0]", "[0;4]") if adjacent else compact)
    for change,code in [("", ""), ("g.clear();","E0499"), ("drop(e);","E0505"),
                        ("v.v0;","E0616"), ("authored::CheckedView::new();","E0599")]:
        Path("probe.rs").write_text(probe.replace("INSERT",change))
        p=subprocess.run([*FLAGS,"--crate-type=lib","--emit=metadata",
                          "probe.rs"],capture_output=True,text=True)
        require((p.returncode!=0 and code in p.stderr) if code else p.returncode==0,p.stderr)
        print("writer borrow",code or "accepted",flush=True)


def record_inputs(w, mode, args, cmd):
    # Identify the material outside the C/Rust site names separately.
    # Include the actual generated solver source and the Rust driver.
    import hashlib
    digest = hashlib.sha256()

    def add(data):
        digest.update(len(data).to_bytes(8, "little"))
        digest.update(data)

    for path in sorted([*w.glob("*.rs"), *w.glob("authored*.c"),
                        w/"authored_leaf.s", *w.glob("packed*.c"), *w.glob("packed_leaf.s"),
                        *w.glob("incumbent*.c"), *w.glob("incumbent_leaf.s"),
                        *w.glob("packed_*.cases"), w/"ibex-aot/src/analyze.rs",
                        w/"laser_rt.h", w/"all.cases"]):
        add(str(path.relative_to(w)).encode())
        add(path.read_bytes())
    if mode == "reverse":
        add((w/"order").read_bytes())
    for arg in [*args, *cmd]:
        add(str(arg).replace(str(w),"$WORK").encode())
    print("trial inputs",mode,digest.hexdigest(),flush=True)
