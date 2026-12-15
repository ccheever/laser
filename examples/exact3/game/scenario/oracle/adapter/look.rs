        let pixels=self.views[index].size_pixels();
        let view=[0.0,0.0,pixels[0] as f32,pixels[1] as f32];
        let mut facts=vec![pixels[0],pixels[1],spec.scale.to_bits()];
        facts.extend(spec.safe_area.map(f32::to_bits));
        facts.extend(look.at_least_points.unwrap_or_default().map(f32::to_bits));
        facts.push(look.inside_view as u32+2*look.inside_safe_area as u32+4*look.at_least_points.is_some() as u32);
        for row in &report.seen {
            if look.target.matches(row) {facts.extend(row.placed.rect.map(f32::to_bits));}
        }
        let mut values=[0;12];
        let outcome=scenario_k::sc_look(&facts,&mut values).unwrap();
        if outcome==2 {
            let mut message = format!("not drawn; report had {} records", report.seen.len());
            if report.seen.is_empty() {
                message += " (a scenario draws with the producers Scenario::renderer gives it)";
            }
            return (Status::Failed, message);
        }
        assert!(outcome<=1);
        let passed=outcome==0;
        let [left,top,right,bottom,x,y,x2,y2,w,h,_,_]=values.map(f32::from_bits);
        let size=[w,h];
        let safe=[x,y,x2,y2];
