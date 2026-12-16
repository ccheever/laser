#[test]
fn routespec_location_paths() {
    use routespec_ffi::exercise;
    let raw = contract::compile("routes nav\n  home \"/\"\n  item \"/items/:id\"\ncomponent App\n  view\n    text \"Home\"\n").unwrap();
    let plan = Plan::new(&raw);
    for name in ["web_routespec_locations", "web_routespec_names"] {
        let got = exercise("declared_rows", name, || declared_rows(&plan));
        assert_eq!(
            format!("{got:?}"),
            format!("{:?}", original_locations::declared_rows(&plan))
        );
    }
    let params = exercise("location_params", "web_routespec_locations", || {
        location_params(&raw)
    });
    let expected = original_locations::location_params(&raw);
    assert_eq!(format!("{params:?}"), format!("{expected:?}"));
    let rows = exercise("location_rows", "web_routespec_locations", || {
        location_rows(&raw, &params)
    });
    let stock = original_locations::location_rows(&raw, &expected);
    assert_eq!(format!("{rows:?}"), format!("{stock:?}"));
    let checked = original_locations::CheckedLocations::new(&stock);
    let reference = original_locations::LocationLookup::checked(&checked, &plan);
    let actual = exercise("checked", "web_routespec_checked", || {
        CheckedLocations::new(&rows)
            .checked(&plan)
            .map(|t| format!("{t:?}"))
    });
    assert_eq!(actual, reference.map(|t| format!("{t:?}")));
    let result = exercise("location_table", "web_routespec_table", || {
        location_table(&plan, |t| Ok(format!("{t:?}")))
    });
    assert_eq!(
        result,
        original_locations::location_table(&plan, |t| Ok(format!("{t:?}")))
    );
}
