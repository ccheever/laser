import re
from .install import body,replace,read

def adapt(text):
    text=replace(text,'        let stacking =\n            SELECT','        Ok(Self {',read('sites'))
    for field,mask in [('root_font',4),('navigation',8),('dialogs',16),('native_views',32),
                       ('field_policy',64),('snap',128),('reorder',256),('refresh',512)]:
        a=text.index('            '+field+': ',text.index('        Ok(Self {'))
        b=text.index(',\n            ',text.index('.any(',a) if field=='field_policy' else a)
        text=text[:a]+f'            {field}: flags&{mask}!=0'+text[b:]
    text=body(text,'image_paint','''
        use exact_core_plan::paint::Tint;
        let mode=ce_bindings::ce_projection_image_paint(kind,kind==2 && self.button_caption(core,row),
            tint==Some(Tint::Current),ink.is_some(),row.layout.is_some_and(|l|l.text.role_ink())).unwrap();
        (mode&1!=0,match mode>>1 {
            0=>tint,1=>None,2=>Some(Tint::Role(row.layout.unwrap().color as u8)),
            3=>ink.map(Tint::Pair),_=>unreachable!(),
        })''')
    text=text.replace('if const { SELECT & exact_core_plan::WINDOWS != 0 }\n                && declared.0 == exact_core_plan::lists::VIEW',
        'if ce_bindings::ce_projection_site(id.slot,self.authored.len() as u32,SELECT,declared.0,exact_core_plan::lists::VIEW).unwrap()==1')
    text=replace(text,'                if row.properties.flag(PropId::Inert', '                (flags, (columns.state)', '''
                #[cfg(exact_canvas_images)]
                let image=kind==Kind::Image;
                #[cfg(not(exact_canvas_images))]
                let image=false;
                flags=ce_bindings::ce_projection_columns(flags,row.properties.flag(PropId::Inert as u16)==Some(true),
                    row.properties.flag(PropId::Autofocus as u16)==Some(true),image,image && crate::carried::image_is_lazy(&row.properties)).unwrap();
''')
    text=replace(text,'        if row.layout.is_some_and(|l| l.display == Display::None)', '        #[cfg(exact_native)]\n        crate::native::press_feedback', '''
        let progress=kind==Kind::Progress && SELECT & exact_core_plan::PROPERTY_WORDS!=0;
        let scaled=if progress {crate::carried::progress_valued_state(&row.properties).map_err(fault)?} else {None};
        let v=ce_bindings::ce_projection_state(state.0,state.1,row.layout.is_some_and(|l|l.display==Display::None),
            progress,scaled.is_some(),scaled.unwrap_or(0)).unwrap();
        state=(v as u32,(v>>32) as u32);
''')
    text=replace(text,'            if !menu_placement.is_empty()', '                insert(sides, exact_scene::MenuCommand::new',read('command'))
    text=text.replace('        for (at, row) in changes {','''        let mut pending=Vec::<u32>::new();
        for (at, row) in changes {''')
    text=replace(text,'            if record != held.node {','            let compared = crate::carried::diff_node_sides(','''
            pending.push(at.try_into().unwrap());
            for v in [held.node,record] {
                pending.extend([v.node,v.generation,v.kind,v.flags,v.x.to_bits(),v.y.to_bits(),
                    v.width.to_bits(),v.height.to_bits(),v.children_offset,v.children_count]);
            }
''')
    text=replace(text,'        staged.items.sort_by_key(', '        helpers::sort_removals',read('stage_edits'))
    text=text.replace('        #[cfg(all(exact_native, exact_scene_admission))]\n        if kind == Kind::Head {\n            if !host.children.is_empty() {','''
        let special=ce_bindings::ce_projection_row(kind as u32,!host.children.is_empty(),SELECT & exact_core_plan::HIDDEN_TEXT != 0,site.node_type==NodeType::Text as u8).unwrap();
        #[cfg(all(exact_native, exact_scene_admission))]
        if special==1 || special==5 {
            if special==5 {''')
    text=replace(text,'        if const { SELECT & exact_core_plan::HIDDEN_TEXT != 0 }\n            && kind == Kind::Box','            return Ok(Item {','        if special==2 {\n')
    text=replace(text,'        !(const { SELECT & exact_core_plan::PAINT_ORDER','\n    }','''
        let active=SELECT & exact_core_plan::PAINT_ORDER!=0 && self.stacking;
        updates.iter().all(|row|{
            let held=last.stacking_inputs.as_ref().and_then(|m|m.get(&row.id));
            let site=if active && held.is_some(){self.site(core,row.id)}else{None};
            let equal=site.zip(held.as_deref()).is_some_and(|((kind,site),prev)|Self::stacking_inputs(core,row,kind,site)==*prev);
            ce_bindings::ce_projection_keeps(active,held.is_some(),site.is_some(),equal).unwrap()
        })''')
    text=body(text,'structure_keeps_stacking',read('stack'))
    text=replace(text,'        if removed.is_empty() && created.is_empty()', '            let map = alloc::rc::Rc::make_mut(rc);','''
        let action=ce_bindings::ce_projection_update_inputs(projection.stacking_inputs.is_some(),
            removed.len() as u32,created.len() as u32).unwrap();
        if action==0 {return;}
        if action==1 {
            let rc=projection.stacking_inputs.as_mut().unwrap();
''')
    return text.replace('} else if !created.is_empty() {','} else if action==2 {')
