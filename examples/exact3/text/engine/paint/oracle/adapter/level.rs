        let here=p.flow.cells[cell];
        let level=k::te_paint_level(here.end_slot(cell as u32),owner_end as u32,self.end as u32,
            self.fit_end as u32,self.ink_end as u32,self.first as u32,self.leading_end as u32,
            self.prefix_spaces.start as u32,self.prefix_spaces.end as u32,p.styles[p.flow.style(cell)].white_space as u32,
            self.b.kind as u32,self.order_levels[cell-self.start].map_or(256,u32::from),
            p.bidi.level(cell).map_or(256,u32::from),owner_end>self.end && p.flow.same_text_item(cell,self.end),
            p.settings.applies(PlaceRule::SpaceAfterPlace),p.settings.applies(PlaceRule::BreakSpacesLevel),
            self.content_fits,self.slots[owner_end.min(self.end)-1-self.start].fits_line,
            self.justification_edges.is_some(),self.selection_extension.is_some()).unwrap();
        level.try_into().ok()
    }
