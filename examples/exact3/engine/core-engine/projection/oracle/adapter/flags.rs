        let mut facts = [kind.flags(), helpers::header_flags::<SELECT>(&self.plan, site, row),
            helpers::editor_flags(row), (kind==Kind::Text) as u32, (kind==Kind::Field) as u32,
            row.layout.is_some_and(|l| l.text.directed()) as u32,
            row.layout.is_some_and(|l| l.direction==exact_core_plan::Direction::Rtl) as u32,
            extended.map_or(0, |e| e.scrollbar_width as u32),
            (SELECT & exact_core_plan::SCROLL_ACTIONS != 0) as u32, (kind==Kind::Scroll) as u32,
            (site.declaration==exact_core_plan::lists::VIEW) as u32,0,0,0,0];
        #[cfg(exact_native)]
        {facts[13] = presentation.target as u32; facts[14] = row.layout.is_some_and(|l| l.pinned_bottom()) as u32;}
        if facts[8]!=0 && facts[9]!=0 && facts[10]==0 {
            let declaration = self.plan.node(exact_plan::NodesId(site.declaration));
            for id in declaration.handlers.iter() {
                match self.plan.handler(id).event {
                    exact_plan::EventKind::Scroll => facts[11]=1,
                    exact_plan::EventKind::Scrollend => facts[12]=1,
                    _ => {}
                }
            }
        }
