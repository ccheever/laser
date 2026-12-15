// Structural projections between the two distinct generated Rust types.
// The shared tables carry the same field names, widths and row keys.
use super::{k, scene};
use exact_core_scene as core;

fn finite(x: f32) -> Result<f32, String> {
    if k::aim_float(x.to_bits()).unwrap() {
        Ok(x)
    } else {
        Err("invalid type: null, expected f32".into())
    }
}
pub(super) fn node(n: core::Node) -> Result<scene::Node, String> {
    Ok(scene::Node {
        node: n.node,
        generation: n.generation,
        kind: n.kind,
        flags: n.flags,
        x: finite(n.x)?,
        y: finite(n.y)?,
        width: finite(n.width)?,
        height: finite(n.height)?,
        children_offset: n.children_offset,
        children_count: n.children_count,
    })
}
#[cfg(exact_native)]
fn ramp(r: core::GradientRamp) -> Result<scene::GradientRamp, String> {
    let mut a = scene::GradientRamp::default();
    a.count = r.count;
    for (v, s) in a.stops.iter_mut().zip(r.stops) {
        v.at = finite(s.at)?;
        v.rgba = s.rgba;
    }
    Ok(a)
}
pub(super) fn project(source: core::Sides) -> Result<scene::Sides, String> {
    let mut dest = scene::Sides::default();
    macro_rules! rows {
        ($field:ident, $ty:ident, $v:ident, $($key:ident : $expr:expr),* $(,)?) => {
            for (key,($v,text)) in source.$field {
                dest.$field.insert(key,(scene::$ty { $($key:$expr),* },text));
            }
        }
    }
    #[cfg(not(exact_native))]
    rows!(texts,Text,v,node:v.node,text_offset:v.text_offset,text_count:v.text_count);
    #[cfg(exact_native)]
    rows!(texts,Text,v, node:v.node,text_offset:v.text_offset,text_count:v.text_count,selectable:v.selectable);
    rows!(labels,Label,v, node:v.node,label_offset:v.label_offset,label_count:v.label_count);
    rows!(roles,Authored,v, node:v.node,role:v.role,state:v.state,value:v.value);
    rows!(fonts,Font,v, node:v.node,size:finite(v.size)?);
    rows!(slops,Slop,v, node:v.node,top:finite(v.top)?,right:finite(v.right)?,bottom:finite(v.bottom)?,left:finite(v.left)?);
    #[cfg(not(exact_native))]
    rows!(entries,Entry,v,visit:v.visit,node:v.node,outlet:v.outlet,order:v.order,presentation:v.presentation,url_offset:v.url_offset,url_count:v.url_count,route:v.route,modal_group:v.modal_group,column:v.column);
    #[cfg(exact_native)]
    rows!(entries,Entry,v, visit:v.visit,node:v.node,outlet:v.outlet,order:v.order,presentation:v.presentation,url_offset:v.url_offset,url_count:v.url_count,route:v.route,modal_group:v.modal_group,column:v.column,presented_stack:v.presented_stack);
    rows!(sites,Site,v, node:v.node,site:v.site);
    rows!(paints,Paint,v, node:v.node,background_light:v.background_light,background_dark:v.background_dark,top:finite(v.top)?,top_light:v.top_light,top_dark:v.top_dark,right:finite(v.right)?,right_light:v.right_light,right_dark:v.right_dark,bottom:finite(v.bottom)?,bottom_light:v.bottom_light,bottom_dark:v.bottom_dark,left:finite(v.left)?,left_light:v.left_light,left_dark:v.left_dark,top_left_x:finite(v.top_left_x)?,top_left_y:finite(v.top_left_y)?,top_right_x:finite(v.top_right_x)?,top_right_y:finite(v.top_right_y)?,bottom_right_x:finite(v.bottom_right_x)?,bottom_right_y:finite(v.bottom_right_y)?,bottom_left_x:finite(v.bottom_left_x)?,bottom_left_y:finite(v.bottom_left_y)?);
    rows!(stacking,PaintOrder,v, node:v.node,rank:v.rank,isolated:v.isolated,policy:v.policy);
    rows!(colours,TextColour,v, node:v.node,light:v.light,dark:v.dark);
    rows!(clips,ClipRect,v, node:v.node,x:finite(v.x)?,y:finite(v.y)?,width:finite(v.width)?,height:finite(v.height)?);
    rows!(headings,Heading,v, node:v.node,level:v.level,size:finite(v.size)?,weight:v.weight);
    #[cfg(not(exact_typography))]
    rows!(typography,TextStyle,v,node:v.node,weight:v.weight,alignment:v.alignment,own_weight:v.own_weight);
    #[cfg(exact_typography)]
    rows!(typography,TextStyle,v, node:v.node,weight:v.weight,alignment:v.alignment,own_weight:v.own_weight,line_height_set:v.line_height_set,line_height:finite(v.line_height)?,baseline:finite(v.baseline)?,clamp:v.clamp,overflow:v.overflow,whitespace:v.whitespace,spacing:finite(v.spacing)?,slant:v.slant,numeric:v.numeric,decoration:v.decoration,direction:v.direction,family:v.family,hyphens:v.hyphens,trim:v.trim,edge:v.edge);
    #[cfg(exact_native)]
    rows!(fields,FieldHints,v, node:v.node,capitalization:v.capitalization,keyboard:v.keyboard,returnkey:v.returnkey,content:v.content,correction_off:v.correction_off,spelling_off:v.spelling_off,multiple:v.multiple,markdown:v.markdown,content_sizing:v.content_sizing,substitutions_off:v.substitutions_off,secure:v.secure,coloured:v.coloured,light:v.light,dark:v.dark,placeholder_offset:v.placeholder_offset,placeholder_count:v.placeholder_count);
    #[cfg(exact_native)]
    rows!(dialogs,Dialog,v, node:v.node,kind:v.kind,commanded:v.commanded,closedby:v.closedby,has_detents:v.has_detents,grabber:v.grabber,title_or_detents_offset:v.title_or_detents_offset,title_or_detents_count:v.title_or_detents_count);
    #[cfg(exact_native)]
    rows!(dialogparts,DialogPart,v, node:v.node,owner:v.owner,part:v.part,style:v.style);
    #[cfg(exact_native)]
    rows!(invocations,Invocation,v, node:v.node,target:v.target,command:v.command);
    #[cfg(exact_native)]
    rows!(effects,Effect,v, node:v.node,opacity:finite(v.opacity)?,interactive:v.interactive,disabled_styled:v.disabled_styled);
    #[cfg(exact_native)]
    rows!(snapports,SnapPort,v, node:v.node,axes:v.axes,mandatory:v.mandatory,padding_top:finite(v.padding_top)?,padding_right:finite(v.padding_right)?,padding_bottom:finite(v.padding_bottom)?,padding_left:finite(v.padding_left)?);
    #[cfg(exact_native)]
    rows!(snapareas,SnapArea,v, node:v.node,owner:v.owner,x_align:v.x_align,y_align:v.y_align,x:finite(v.x)?,y:finite(v.y)?,width:finite(v.width)?,height:finite(v.height)?);
    #[cfg(exact_native)]
    rows!(hrefs,Href,v, node:v.node,external:v.external,springload:v.springload,destination_offset:v.destination_offset,destination_count:v.destination_count);
    #[cfg(exact_native)]
    rows!(gestures,Gesture,v, node:v.node,style_mask:v.style_mask,tx:finite(v.tx)?,ty:finite(v.ty)?,scale:finite(v.scale)?,rotate:finite(v.rotate)?,opacity:finite(v.opacity)?,height:finite(v.height)?,target_depth:v.target_depth,spec_offset:v.spec_offset,spec_count:v.spec_count);
    #[cfg(exact_native)]
    rows!(reorders,Reorder,v, node:v.node,role:v.role,parent_list:v.parent_list,row_node:v.row_node,flags:v.flags,index:v.index,id_len:v.id_len,first_y:finite(v.first_y)?,text_offset:v.text_offset,text_count:v.text_count);
    #[cfg(exact_native)]
    rows!(chrome,Chrome,v, node:v.node,bar:v.bar,mode:v.mode,large:v.large,scroll:v.scroll,header:v.header,back:v.back,title_weight:v.title_weight,subtitle:v.subtitle,title_offset:v.title_offset,title_count:v.title_count);
    #[cfg(exact_native)]
    rows!(chrome_items,ChromeItem,v, node:v.node,route:v.route,header:v.header,ordinal:v.ordinal,flags:v.flags,results:v.results,spec_offset:v.spec_offset,spec_count:v.spec_count);
    #[cfg(exact_native)]
    rows!(viewports,ViewportFit,v, node:v.node,cover:v.cover);
    #[cfg(exact_native)]
    rows!(covered,Covered,v, node:v.node,whole:v.whole);
    #[cfg(exact_native)]
    rows!(videos,VideoMedia,v, node:v.node,flags:v.flags,fit:v.fit,src_offset:v.src_offset,src_count:v.src_count);
    #[cfg(exact_native)]
    rows!(native_views,NativeViewData,v, node:v.node,payload_offset:v.payload_offset,payload_count:v.payload_count);
    #[cfg(exact_native)]
    rows!(materials,Material,v, node:v.node,material:v.material,group:v.group,group_spacing:finite(v.group_spacing)?,interactive:v.interactive,tinted:v.tinted,tint_light:v.tint_light,tint_dark:v.tint_dark,button_style:v.button_style);
    #[cfg(exact_native)]
    rows!(tab_bars,TabBar,v, node:v.node,outlet:v.outlet,accessory:v.accessory,hidden:v.hidden,selected_index:v.selected_index,item_count:v.item_count);
    #[cfg(exact_native)]
    rows!(tab_bar_accessories,TabBarAccessory,v, node:v.node,bar:v.bar);
    #[cfg(exact_native)]
    rows!(tab_bar_items,TabBarItem,v, node:v.node,bar:v.bar,ordinal:v.ordinal,flags:v.flags,spec_offset:v.spec_offset,spec_count:v.spec_count);
    #[cfg(exact_native)]
    rows!(shadows,BoxShadow,v, node:v.node,wire_offset:v.wire_offset,wire_count:v.wire_count);
    #[cfg(exact_native)]
    rows!(transforms,Transform,v, node:v.node,tx:finite(v.tx)?,ty:finite(v.ty)?,tx_pct:finite(v.tx_pct)?,ty_pct:finite(v.ty_pct)?,tz:finite(v.tz)?,scale:finite(v.scale)?,angle:finite(v.angle)?,axis_x:finite(v.axis_x)?,axis_y:finite(v.axis_y)?,axis_z:finite(v.axis_z)?,continuous:v.continuous,touch_action:v.touch_action,transitions:v.transitions,scale_timing:scene::TransitionTiming {curve:v.scale_timing.curve,duration:finite(v.scale_timing.duration)?,delay:finite(v.scale_timing.delay)?,stiffness:finite(v.scale_timing.stiffness)?,damping:finite(v.scale_timing.damping)?,mass:finite(v.scale_timing.mass)?,x1:finite(v.scale_timing.x1)?,y1:finite(v.scale_timing.y1)?,x2:finite(v.scale_timing.x2)?,y2:finite(v.scale_timing.y2)?},opacity_timing:scene::TransitionTiming {curve:v.opacity_timing.curve,duration:finite(v.opacity_timing.duration)?,delay:finite(v.opacity_timing.delay)?,stiffness:finite(v.opacity_timing.stiffness)?,damping:finite(v.opacity_timing.damping)?,mass:finite(v.opacity_timing.mass)?,x1:finite(v.opacity_timing.x1)?,y1:finite(v.opacity_timing.y1)?,x2:finite(v.opacity_timing.x2)?,y2:finite(v.opacity_timing.y2)?},translate_timing:scene::TransitionTiming {curve:v.translate_timing.curve,duration:finite(v.translate_timing.duration)?,delay:finite(v.translate_timing.delay)?,stiffness:finite(v.translate_timing.stiffness)?,damping:finite(v.translate_timing.damping)?,mass:finite(v.translate_timing.mass)?,x1:finite(v.translate_timing.x1)?,y1:finite(v.translate_timing.y1)?,x2:finite(v.translate_timing.x2)?,y2:finite(v.translate_timing.y2)?},height_timing:scene::TransitionTiming {curve:v.height_timing.curve,duration:finite(v.height_timing.duration)?,delay:finite(v.height_timing.delay)?,stiffness:finite(v.height_timing.stiffness)?,damping:finite(v.height_timing.damping)?,mass:finite(v.height_timing.mass)?,x1:finite(v.height_timing.x1)?,y1:finite(v.height_timing.y1)?,x2:finite(v.height_timing.x2)?,y2:finite(v.height_timing.y2)?},layout_timing:scene::TransitionTiming {curve:v.layout_timing.curve,duration:finite(v.layout_timing.duration)?,delay:finite(v.layout_timing.delay)?,stiffness:finite(v.layout_timing.stiffness)?,damping:finite(v.layout_timing.damping)?,mass:finite(v.layout_timing.mass)?,x1:finite(v.layout_timing.x1)?,y1:finite(v.layout_timing.y1)?,x2:finite(v.layout_timing.x2)?,y2:finite(v.layout_timing.y2)?},background_timing:scene::TransitionTiming {curve:v.background_timing.curve,duration:finite(v.background_timing.duration)?,delay:finite(v.background_timing.delay)?,stiffness:finite(v.background_timing.stiffness)?,damping:finite(v.background_timing.damping)?,mass:finite(v.background_timing.mass)?,x1:finite(v.background_timing.x1)?,y1:finite(v.background_timing.y1)?,x2:finite(v.background_timing.x2)?,y2:finite(v.background_timing.y2)?});
    #[cfg(exact_native)]
    rows!(menu_commands,MenuCommand,v, node:v.node,flags:v.flags,spec_offset:v.spec_offset,spec_count:v.spec_count);
    #[cfg(exact_native)]
    rows!(form_controls,FormControl,v, node:v.node,flags:v.flags,value:finite(v.value)?,min:finite(v.min)?,max:finite(v.max)?,step:finite(v.step)?);
    #[cfg(exact_native)]
    rows!(shortcuts,Shortcut,v, node:v.node,chords_offset:v.chords_offset,chords_count:v.chords_count);
    #[cfg(exact_native)]
    rows!(context_menus,ContextMenu,v, node:v.node,target:v.target);
    rows!(scroll_extents,ScrollExtent,v, node:v.node,width:finite(v.width)?,height:finite(v.height)?,keyboard_dismissal:v.keyboard_dismissal);
    #[cfg(exact_native)]
    rows!(field_insets,FieldInsets,v, node:v.node,top:finite(v.top)?,right:finite(v.right)?,bottom:finite(v.bottom)?,left:finite(v.left)?);
    #[cfg(exact_native)]
    rows!(webview_sources,WebViewSource,v, node:v.node,src_offset:v.src_offset,src_count:v.src_count);
    #[cfg(exact_native)]
    rows!(advisory_titles,AdvisoryTitle,v, node:v.node,text_offset:v.text_offset,text_count:v.text_count);
    #[cfg(exact_native)]
    rows!(pointer_targets,PointerTarget,v, node:v.node,down:v.down,motion:v.motion,up:v.up,text_offset:v.text_offset,text_count:v.text_count);
    #[cfg(exact_native)]
    rows!(drag_offers,DragOffer,v, node:v.node,plain_end:v.plain_end,html_end:v.html_end,type_end:v.type_end,data_end:v.data_end,assets_end:v.assets_end,has_pictures:v.has_pictures,drag_start:v.drag_start,drag_end:v.drag_end,lift_shape:v.lift_shape,lift_inset:finite(v.lift_inset)?,lift_radius:finite(v.lift_radius)?,lift_ground:v.lift_ground,payload_offset:v.payload_offset,payload_count:v.payload_count);
    #[cfg(exact_native)]
    rows!(drop_targets,DropTarget,v, node:v.node,type_end:v.type_end,drag_enter:v.drag_enter,drag_over:v.drag_over,drag_leave:v.drag_leave,payload_offset:v.payload_offset,payload_count:v.payload_count);
    #[cfg(exact_native)]
    rows!(press_cues,PressCue,v, node:v.node,cue:v.cue);
    #[cfg(exact_native)]
    rows!(foreground_blurs,ForegroundBlur,v, node:v.node,radius:finite(v.radius)?);
    #[cfg(exact_native)]
    rows!(scroll_edges,ScrollEdge,v, node:v.node,effect:v.effect,soft:v.soft,hard:v.hard,hidden:v.hidden);
    #[cfg(exact_native)]
    rows!(refreshes,Refresh,v, node:v.node,flags:v.flags);
    #[cfg(exact_native)]
    rows!(press_feedback,PressFeedback,v, node:v.node,opacity:finite(v.opacity)?,scale:finite(v.scale)?,bg_light:v.bg_light,bg_dark:v.bg_dark,flags:v.flags);
    #[cfg(exact_native)]
    rows!(keyframe_anims,KeyframeAnim,v, node:v.node,flags:v.flags,wire_offset:v.wire_offset,wire_count:v.wire_count);
    #[cfg(exact_native)]
    rows!(gradients,LinearGradient,v, node:v.node,start_x:finite(v.start_x)?,start_y:finite(v.start_y)?,end_x:finite(v.end_x)?,end_y:finite(v.end_y)?,light:ramp(v.light)?,dark:ramp(v.dark)?);
    #[cfg(exact_native)]
    rows!(text_selections,TextSelection,v, node:v.node,enabled:v.enabled);
    #[cfg(exact_native)]
    rows!(keyboard_hints,KeyboardHints,v, node:v.node,flags:v.flags,rank:v.rank);
    rows!(colour_roles,ColourRoles,v, node:v.node,background:scene::ColourRole::of(v.background as u32).unwrap(),top:scene::ColourRole::of(v.top as u32).unwrap(),right:scene::ColourRole::of(v.right as u32).unwrap(),bottom:scene::ColourRole::of(v.bottom as u32).unwrap(),left:scene::ColourRole::of(v.left as u32).unwrap(),text:scene::ColourRole::of(v.text as u32).unwrap(),tint:scene::ColourRole::of(v.tint as u32).unwrap(),symbol_tint:scene::ColourRole::of(v.symbol_tint as u32).unwrap(),inset:v.inset);
    rows!(row_templates,RowTemplate,v, node:v.node,template_id:v.template_id);
    rows!(runtime_vectors,RuntimeVector,v, node:v.node,flags:v.flags,fill_role:v.fill_role,stroke_role:v.stroke_role,grad_top:v.grad_top,grad_bottom:v.grad_bottom,wire_offset:v.wire_offset,wire_count:v.wire_count);
    rows!(vector_hit_targets,VectorHitTarget,v, node:v.node,point_count:v.point_count,x_min:finite(v.x_min)?,x_max:finite(v.x_max)?,y_min:finite(v.y_min)?,y_max:finite(v.y_max)?,targets_offset:v.targets_offset,targets_count:v.targets_count);
    Ok(dest)
}
