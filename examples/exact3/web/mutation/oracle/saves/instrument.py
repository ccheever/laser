"""Keep all original assertions and arguments in the additional history run."""
def observers(original):
    def section(left,right):
        i=original.index(left)
        return original[i:original.index(right,i)]
    dims=section('#[test]\nfn saves_product_dimensions_are_closed','#[test]\nfn saves_hostless_engine_witnesses')
    dims=dims.replace('    let rows: Vec<_> = product.iter()', '''    for s in &product { witness::check_blocking(s); }
    let rows: Vec<_> = product.iter()''')
    dims=dims.replace('    let history =','    let mut checked = witness::Histories::default();\n    let history =')
    dims=dims.replace('    assert_ne!(\n        history(a),','''    checked.push(history(a).as_bytes());
    checked.push(history(b).as_bytes());
    assert_ne!(
        history(a),''')
    dims=dims.replace('    println!("saves product:', '    checked.check();\n    println!("saves product:')
    alias=section('fn distinct_histories','fn saves_byte_refusals')
    alias=alias.replace('fn distinct_histories(','''fn distinct_histories(rows: &[saves_product::Scenario]) -> bool {
    let result=rust_distinct(rows);
    assert_eq!(result,witness::distinct(rows));
    result
}
fn rust_distinct(''')
    rest=original[original.index('#[test]\n#[ignore = "Whole-product history audit runs hourly."]'):]
    rest=rest.replace('#[ignore = "Whole-product history audit runs hourly."]','')
    rest=rest.replace('    let mut aliases = vec![];', '''    let mut checked=witness::Histories::default();
    let mut aliases = vec![];''')
    rest=rest.replace('        let hash = Sha256::digest(bytes).to_vec();','''        let hash = Sha256::digest(&bytes).to_vec();
        checked.digest(&bytes,&hash);''')
    rest=rest.replace('    let table: serde_json::Value =','    assert_eq!(checked.check(),ranges);\n    let table: serde_json::Value =')
    assert dims.count('checked.push')==4 and rest.count('checked.digest')==1
    return dims+alias+rest
