// Exercise the resolver's actual recursion and result before the parent
// can retry an unresolved value through StyleProps::set_dynamic.
fn main() {
    let table = theme::kinded([
        ("token", "black", false, Color, false),
        ("space.md", "1px + 2px", false, Length, false),
        ("token", "calc(space.md * 2)", false, Length, false),
    ]);
    let _scope = theme::bind(&table);
    let mut name = [0; 8];
    let column = 2;
    let (host, metric) = scale::COLUMNS[column as usize];
    assert_eq!(collection_column(column, false, &mut name), Some(host));
    assert_eq!(
        collection_cell("space.sm", column),
        scale::of("space.sm", metric).map(|v| scale::css(v).into())
    );
    let expected = reference::run("token", &table, metric, 0).unwrap();
    assert_eq!(&*expected, "6px");
    let actual = measure_length_in("token", &table, column, 0).unwrap();
    assert_eq!(actual, expected);
    let value = StyleValue::Text(actual.as_ref().into());
    let mut style = exact_kernel_style::StyleProps::default();
    style.set_dynamic(StyleId::MarginTop, &value).unwrap();
    let exact_kernel_style::style::Dimension::Points(px) = style.margin_top else {
        panic!("expected an absolute length")
    };
    assert_eq!(px, calc::narrow(6.0));
    assert_eq!(
        collection_style(&value).map(f32::to_bits),
        Some(px.to_bits())
    );
}
