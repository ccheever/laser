        let here=p.flow.cells[cell];
        let level=k::te_paint_level(here.end_slot(paint_index(cell)),paint_index(owner_end),paint_index(self.end),
            paint_index(self.fit_end),paint_index(self.ink_end),paint_index(self.first),self.width.leading_end,
            self.width.prefix_start,self.width.prefix_end,p.styles[p.flow.style(cell)].white_space as u32,
            self.b.kind as u32,self.order_levels[cell-self.start].map_or(256,u32::from),
            match self.ink.row(cell-self.start)[5]{255=>256,n=>n},owner_end>self.end && p.flow.same_text_item(cell,self.end),
            p.settings.applies(PlaceRule::SpaceAfterPlace),p.settings.applies(PlaceRule::BreakSpacesLevel),
            self.content_fits,self.slots[owner_end.min(self.end)-1-self.start].fits_line,
            self.justification_edges.is_some(),self.selection_extension.is_some()).unwrap();
        level.try_into().ok()
    }
