// Adapt only the trait name so the original provider fits the same Plan.
#[cfg(test)]
impl LocationLookup for original_locations::CheckedLocations<'_> {
    fn checked(&self, plan: &Plan) -> Checked<'_> {
        original_locations::LocationLookup::checked(self, plan)
    }
}

#[test]
fn routespec_table_trace() {
    fn trace(
        raw: &exact_plan::Plan,
        lookup: Option<&dyn LocationLookup>,
        stock: bool,
        observe: bool,
    ) -> Vec<(Result<String, String>, usize, usize, usize, usize)> {
        let mut plan = Plan::new(raw);
        plan.locations = lookup;
        let calls = std::cell::Cell::new(0);
        let mut log = vec![];
        for (bypass, url) in [
            (false, "/"),
            (false, "/missing"),
            (true, "/other"),
            (false, "/"),
        ] {
            let w = std::rc::Rc::get_mut(&mut plan.facts.publication_work).unwrap();
            w.rebuild_location_table = bypass;
            #[cfg(debug_assertions)]
            if observe {
                w.routing = Some(Default::default());
            }
            let apply = |table: &Routes<'_>| {
                calls.set(calls.get() + 1);
                let found = table.open(url).map_err(|e| e.to_string())?;
                table.url(&found).map_err(|e| e.to_string())
            };
            let result = if stock {
                original_locations::location_table(&plan, apply)
            } else {
                location_table(&plan, apply)
            };
            let w = &plan.facts.publication_work;
            log.push((
                result,
                calls.get(),
                w.location_checks.get(),
                w.location_validation_visits.get(),
                w.location_lookup_visits.get(),
            ));
        }
        log
    }
    let mut compared = 0;
    for invalid in [false, true] {
        let mut raw = contract::compile("routes nav\n  home \"/\"\n  other \"/other\"\ncomponent App\n  view\n    text \"Home\"\n").unwrap();
        if invalid {
            let first = raw.routes[0].name;
            raw.routes[1].name = first;
        }
        let params = original_locations::location_params(&raw);
        let routes = original_locations::location_rows(&raw, &params);
        for observe in [false, true] {
            for cached in [false, true] {
                let original = original_locations::CheckedLocations::new(&routes);
                let adapted = CheckedLocations::new(&routes);
                let expected = trace(&raw, cached.then_some(&original), true, observe);
                let actual = trace(&raw, cached.then_some(&adapted), false, observe);
                assert_eq!(expected[0].0.is_err(), invalid);
                assert_eq!(
                    actual, expected,
                    "invalid={invalid} cached={cached} observe={observe}"
                );
                compared += expected.len();
            }
        }
    }
    println!("{compared} location events matched");
}
