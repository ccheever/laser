            let geometry = |left:LayoutUnit,right:LayoutUnit,closed:bool| {
                engine_k::te_selection_band(left.raw(),right.raw(),p.settings.width.raw(),indent,
                    !p.tabs().is_empty(),p.base_at(self.start)==1,
                    p.settings.applies(PlaceRule::TabRange),closed).unwrap()
            };
