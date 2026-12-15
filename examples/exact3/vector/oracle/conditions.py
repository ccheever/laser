"""Use original plan inputs and reference decisions from the pinned checkout."""
from pathlib import Path
import os

lower = Path("vector/src/lower.rs").read_text()
args = Path("vector/tests/arguments.rs").read_text()
fold = Path("vector/tests/folding.rs").read_text()
original = lower[lower.index('fn operand('):lower.index('    "selection kept as a region')]
original += lower[lower.index('    "selection kept as a region'):lower.index('\n}',lower.index('    "selection kept as a region'))+2]
original += """
fn original_reason(plan:&Plan,r:&exact_plan::RegionsRow) -> String {
    use exact_plan::RegionKind;
""" + lower[lower.index("            let reason = match (r.kind,"):lower.index("            regions.entry(")] + """
    reason
}
mod conditions {
    fn capture(src: &str) -> Result<exact_plan::Plan, String> {
        let p = contract::compile(src).map_err(|e|e.to_string())?;
        super::plan(p.clone());
        Ok(p)
    }
"""
calls = []
for name in [
    "state_owning_constant_conditions_lower_but_refuse_vector_baking",
    "unknown_conditions_are_distinct_from_named_budget_limits_and_runtime_reads",
    "expansion_substitutes_a_child_derive_before_svg_folding",
    "kept_svg_runtime_conditions_do_not_claim_constancy",
    "drawing_a_shape_for_each_row_names_the_unsupported_loop",
]:
    start = args.index("fn " + name + "()")
    body = args[start:args.index("\n}", start)+2]
    assert "contract::compile(" in body
    original += body.replace("contract::compile(", "capture(") + "\n"
    calls.append(name + "();")
for name in ["source", "over_budget_conditions", "missing_families"]:
    start = fold.index("fn " + name + "(")
    original += "pub " + fold[start:fold.index("\n}",start)+2] + "\n"
original += "pub fn exercise() {\n" + "\n".join(calls) + """
    for (condition,functions,spent) in over_budget_conditions() {
        let source=source(&condition,&functions,false);
        let p=capture(&source).unwrap();
        assert!(exact_vector::bake(&p).unwrap_err().contains(&format!("spent {spent}")));
    }
}
}
"""

for name in ["geometry_failures", "paint_failures"]:
    start = args.index("fn " + name + "(")
    original += args[start:args.index("\n}", start)+2] + "\n"

lower_tests = Path("vector/tests/lowering.rs").read_text()
start = lower_tests.index("fn wire_limits_are_refused_before_encoding_and_boundaries_round_trip()")
end = lower_tests.index('    assert!(err.contains("more than 65535 dynamic paint rows")',start)
body = lower_tests[start:lower_tests.index("\n",end)]
for target,kind,count in [("over_path",2,65536),("over_poly",3,65536),("over_label",1,65536),("over_nodes",0,65535),("over_rows",4,65535)]:
    at = "let err = exact_vector::bake(&"+target+").unwrap_err();"
    assert body.count(at)==1
    body = body.replace(at, at + """
    let reasons=lower_plan(&"""+target+""",None).1;
    assert_eq!(reasons.len(),1);
    emit("ceiling",&words(&["""+str(kind)+","+str(count)+"""]),reasons[0].what.as_bytes());
    """)
original += "\n#[allow(unused_imports)]\n"+body+"\n}\n"
(Path(os.environ["work"])/"regions.rs").write_text(original)
