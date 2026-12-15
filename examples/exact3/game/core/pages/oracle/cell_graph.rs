// Exercise the imported record and the contract on the native ABI too.
#[allow(dead_code, unused_imports)]
mod graph {
    include!("graph/cell_graph.rs");
}
use graph::*;
fn main() {
    let cell = |word| GcPagesCell {
        tag: 1,
        word,
        ..Default::default()
    };
    let src = [cell(5), cell(6)];
    let mut dst = [GcPagesCell::default(); 2];
    assert_eq!(
        gc_pages_copy_and_set(&src, &mut dst, 1, cell(7)).unwrap(),
        1
    );
    assert_eq!(dst, [cell(5), cell(7)]);
    assert!(gc_pages_copy_and_set(&src, &mut dst, 2, cell(8)).is_err());
    assert_eq!(dst, [cell(5), cell(7)]);
    assert_eq!(
        gc_pages_copy_and_set(&src, &mut dst[..1], 0, cell(8)).unwrap(),
        5
    );
    assert_eq!(dst, [cell(5), cell(7)]);
    assert_eq!(src, [cell(5), cell(6)]);
    println!("shared cell copy, edit and refusals matched");
}
