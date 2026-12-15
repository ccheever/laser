        let actions = ce_bindings::ce_product_selection(
            links.style_column.is_some(), ROUTES, links.routes.is_some(),
        ).unwrap();
        let style_column = if actions & 1 != 0 { Some(host.column) } else { links.style_column };
        let column = exact_core_plan::vocab::column_index(host.column);
        let routes = if actions & 2 != 0 { Some(routing::checked(links.routes.unwrap())) } else { None };
        let links = Links { style_column, routes, ..links };
