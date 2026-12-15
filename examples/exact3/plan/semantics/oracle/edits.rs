use exact_plan::{builder::PlanBuilder, *};
use std::borrow::Cow;
fn literal(s: &[u8]) -> String {
    format!(
        "b\"{}\"",
        s.iter().map(|b| format!("\\x{b:02x}")).collect::<String>()
    )
}
fn repack(p: &Plan, all: bool) {
    let mut original = p.clone();
    let mut before = Vec::new();
    original.each_bytes_mut(&mut |b| before.push(b.offset as u64 | ((b.len as u64) << 32)));
    let mut expected = p.clone();
    if all {
        expected = p.without_compiled_values()
    } else {
        expected.clear_account_initials(&[ResourceSource::Account, ResourceSource::Ordinary])
    }
    let mut after = Vec::new();
    expected.each_bytes_mut(&mut |b| after.push(b.offset as u64 | ((b.len as u64) << 32)));
    println!("---\n\tvar input: FixedArray[u64,6]=fixed_new()\n\tvar dst: FixedArray[u8,32]=fixed_new()\n\tvar offsets: FixedArray[u64,6]=fixed_new()");
    for (i, v) in before.iter().enumerate() {
        println!("\tinput[{i}]={v}");
    }
    println!("\tlet n=plan_semantics_data(bytes: {}, ranges: input.as_slice(), sources: b\"\\x02\\x00\", n: 2, all: {all}, edit output: dst.as_mut_slice(), edit offsets: offsets.as_mut_slice())",literal(&p.data));
    println!("\tif n!={}: return false", expected.data.len());
    for (i, v) in after.iter().enumerate() {
        println!("\tif offsets[{i}]!={v}: return false");
    }
    println!(
        "\treturn base_compare(a: dst.as_slice().take(as_u32(n)), b: {})==0",
        literal(&expected.data)
    );
}
fn main() {
    let mut b = PlanBuilder::new(1, 1);
    let ty = b.primitive(TypeKind::String);
    b.resource("a", "one", &[], ty, None);
    b.resource("b", "two", &[], ty, None);
    let mut p = b.finish().unwrap();
    p.data = Cow::Owned(b"--baacccx".to_vec());
    p.resources[0].initial = Bytes { offset: 3, len: 2 };
    p.resources[1].initial = Bytes { offset: 2, len: 1 };
    p.resources[1].initial_args = Bytes { offset: 3, len: 2 };
    p.resources[0].placeholder_value = Bytes { offset: 5, len: 3 };
    p.resources[1].placeholder_value = Bytes { offset: 5, len: 3 };
    repack(&p, true);
    repack(&p, false);
    let mut b = PlanBuilder::new(1, 1);
    b.theme_entry("ink", "", "red");
    let original = b.finish().unwrap();
    let old = original.theme[0].value.0;
    let mut edited = original.clone();
    edited.strings.set(old as usize, "blue");
    let status = match original.with_design(&edited) {
        None => 0,
        Some(Cow::Borrowed(_)) => 1,
        Some(Cow::Owned(_)) => 2,
    };
    let n = original.strings.len();
    let mut values = vec![0u8; n];
    values[old as usize] = 1;
    println!("---\n\tvar left: FixedArray[u64,{n}]=fixed_new()\n\tvar right: FixedArray[u64,{n}]=fixed_new()\n\tvar ids: FixedArray[u32,1]=fixed_new()\n\tids[0]={old}\n\tvar strings: FixedArray[u64,{n}]=fixed_new()\n\tvar mapped: FixedArray[u32,1]=fixed_new()");
    let pack = |name: &str, p: &Plan| {
        let mut bytes = Vec::new();
        for (i, s) in p.strings.iter().enumerate() {
            let span = bytes.len() as u64 | ((s.len() as u64) << 32);
            println!("\t{name}[{i}]={span}");
            bytes.extend(s.as_bytes());
        }
        literal(&bytes)
    };
    let a = pack("left", &original);
    let b = pack("right", &edited);
    println!("\treturn plan_with_design(structure: {}, other: {}, code: {}, new_code: {}, old: {a}, next: {b}, values: {}, left: left.as_slice(), right: right.as_slice(), ids: ids.as_slice(), sources: ids.as_slice(), edit strings: strings.as_mut_slice(), edit mapped: mapped.as_mut_slice())=={status}",literal(&original.structure()),literal(&edited.structure()),literal(&original.code),literal(&edited.code),literal(&values));
}
