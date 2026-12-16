        let ends=(self.width.text_start!=u32::MAX).then_some((self.width.text_start as usize,self.width.text_end as usize));
        let keep_spaces=ends.is_some_and(|(first,i)|{
            if !k::te_paint_space_probe(p.flow.cells[i].end_slot(i as u32),self.b.kind as u32,
                p.styles[p.flow.style(i)].white_space as u32,p.settings.applies(PlaceRule::BreakSpacesLevel)).unwrap(){return false}
            let items=p.break_space_items();
            let item=&items[items.partition_point(|item|item.end<=i)];
            let h=p.spaced_hyphens();
            let extra=item.start.checked_sub(1).and_then(|prev|h.binary_search_by_key(&prev,|a|a.cell).ok()).map_or(0.,|j|h[j].width);
            k::te_paint_keep(first as u32,i as u32,item.start as u32,item.end as u32,self.used,self.available,
                p.prefix[item.start],p.prefix[i+1],p.prefix[item.end],extra).unwrap()
        });
        if let Some((first,last))=ends {
            let next=p.flow.cells.get(self.end).is_some_and(|c|c.is_text());
            if k::te_paint_continuation(self.b.kind as u32,self.start as u32,self.fit_end as u32,first as u32,last as u32,
                self.ink_end as u32,self.start>0 && p.flow.cells[self.start-1].is_forced_break(),
                p.settings.applies(PlaceRule::SpaceAfterPlace),next,next && p.flow.same_text_item(last,self.end),
                fast::cp(p,first),self.x-self.origin,self.available).unwrap() {
                self.width.prefix_start=first as u32; self.width.prefix_end=first as u32+1;
            }
        }
