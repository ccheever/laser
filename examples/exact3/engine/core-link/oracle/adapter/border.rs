    for node in p.nodes.iter() {
        let mut edits=Vec::new();
        for bid in node.bindings.iter() {
            let b=p.binding(bid);
            if b.kind!=BindingKind::Style {continue;}
            let Some(sid)=StyleId::from_bit(u32::from(b.id)) else {continue};
            use StyleId::*;
            let style=|side:u32|{
                let silent=all_closed(&b,&border_style_value_silent);
                let inset=exact_core_plan::binding_literal_value(p,&b).is_some_and(|v|border_style_value_inset(&b,&v));
                side*4 | (silent as u32)<<4 | (inset as u32)<<5
            };
            let width=|side:u32| 1 | side*4 | (border_width_literal_zero(&b) as u32)<<4;
            let color=|side:u32|{
                let fixed = exact_core_plan::binding_literal_value(p,&b).is_some_and(|v|{
                    each_expanded(&b,&v,&|ev| border_color_value_literal(&b,ev))
                }) || exact_core_plan::closed_values(p,&b,|v|{
                    each_expanded(&b,&v,&|ev|border_color_value_literal(&b,ev)).then_some(())
                }).is_some();
                2 | side*4 | (fixed as u32)<<4
                    | (all_closed(&b,&border_color_value_literal) as u32)<<5
                    | (all_closed(&b,&border_color_value_literal_or_current) as u32)<<6
                    | (all_closed(&b,&border_color_value_role_free) as u32)<<7
            };
            edits.push(match sid {
                TextColor=>3 | (exact_core_plan::binding_literal_value(p,&b).is_some_and(|v|{
                    each_expanded(&b,&v,&|ev|text_color_value_literal(&b,ev))
                }) as u32)<<4,
                BorderStyleTop=>style(0),BorderStyleRight=>style(1),BorderStyleBottom=>style(2),BorderStyleLeft=>style(3),
                BorderWidthTop=>width(0),BorderWidthRight=>width(1),BorderWidthBottom=>width(2),BorderWidthLeft=>width(3),
                BorderColorTop=>color(0),BorderColorRight=>color(1),BorderColorBottom=>color(2),BorderColorLeft=>color(3),
                _=>continue,
            });
        }
        if crate::bridge::ffi::cl_border_roles(&edits).unwrap(){return true;}
    }
    false
