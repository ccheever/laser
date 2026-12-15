        let actions = ce_bindings::ce_product_selection(
            host.column as u32, links.style_column.is_some(), ROUTES, links.routes.is_some(),
        ).unwrap();
        assert_ne!(actions, u32::MAX);
        let style_column = if actions & 1 != 0 { Some(host.column) } else { links.style_column };
        let column = (actions >> 2) as usize;
        let routes = if actions & 2 != 0 { Some(routing::checked(links.routes.unwrap())) } else { None };
        let links = Links { style_column, routes, ..links };
