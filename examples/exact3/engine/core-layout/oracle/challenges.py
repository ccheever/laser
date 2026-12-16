"""Post-success challenges for generated bindings. Keep all loans valid."""
tracks = """for row in dst[3..].chunks_exact_mut(7) {
    if matches!(row[1],3|4|6) && row[2]!=3 { row[3]^=1; }
}"""
copy = """if out_ret<=1 && state[0]>0 && part[0].is_ascii_alphabetic() { part[0]^=1; }"""
changes = {
    "cl_table_part":"if kind==16 {out_ret=0;}",
    "cl_table_context":"if out_ret==1 {out_ret=2;}",
    "cl_res_page":"""if slot==u32::MAX {
        static FIRST:std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(true);
        if FIRST.swap(false,std::sync::atomic::Ordering::Relaxed) {out_ret^=1;}
    }""",
    "cl_res_chunk":"if out_ret&15==3 {out_ret=0;}",
    "cl_label_chunk":"if out_ret>0 && dst[0].is_ascii() {dst[0]^=1;}",
    "cl_columns_install": "if out_ret==0 && plan[0]==4 && plan[5]==17 {plan[6]=plan[8];}",
    "cl_columns_query": "if dst.len()>3 {"+tracks+"}",
    "cl_resolve_tracks": tracks,
    "cl_option_labels": """if out_ret>0 && out_ret<=labels.len() as u64 {
        if let Some(ch)=labels[..out_ret as usize].iter_mut().find(|v|v.is_ascii()) { *ch^=1; }
    }""",
    "cl_select_measure": "if out_ret==3 {cache[1]^=1;}",
    "cl_select_refresh": "if stage==0 {out_ret=0;}",
    "cl_undo_settle": "out_ret=0;",
    "cl_undo_transfer": "if mode==2 && row[0]==3 && row[2]>1 {row[1]^=1;}",
    "cl_undo_cursor": "if op==0 && result[2]==127 {result[2]=126;}",
    "cl_sizes": "if op==0 && out_ret!=0 {out_ret^=1;}",
    "cl_order": "if out_ret>1 && plan[0]>0 && count==6 {plan[1]=0;}",
    "cl_lines": "if op==0 && out_ret!=0 {out_ret^=1;}",
    "cl_hist_words": "out_ret+=2;",
    "cl_window_slots": "out_ret+=1;",
    "cl_edit_window": "if out_ret==4 {out_ret=1;}",
    "cl_copy_window": copy,
    "cl_res_change": "if out_ret&15==3 {out_ret-=2;}",
    "cl_res_find": "if out_ret!=0 {out_ret=0;}",
    "cl_res_index": "if !remove && out_ret==1 {out_ret=2;}",
    "cl_place": "dst[0]^=1;",
    "cl_delta_frame": "frame[0]^=1;",
    "cl_scroll_bounds": "dst[0]^=1;",
    "cl_interior": "if out_ret!=0 {dst[0]^=1;}",
    "cl_root_meta": "if out_ret&1!=0 {words[0]^=1;}",
    "cl_leaf_sizing": "if out_ret==1 {out_ret=0;}",
    "cl_overflow": "if out_ret==0 {out_ret=1;}",
    "cl_terminal_kind": "if out_ret==1 {out_ret=0;}",
    "cl_drain_undo": "result[2]^=1;",
    "cl_form_group": "dst[0]^=1;",
    "cl_quantize_terminal_style": "style[0]^=1;",
    "cl_eval_font_ops": "dst[1]^=1;",
    "cl_edit_poll": "if has_previous && out_ret>>32==3 {out_ret=1<<32;}",
    "cl_copy_edit": copy,
    "cl_orphans": "if out_ret==8 {out_ret=7;}",
    "cl_face_font_id": "out_ret^=1;",
    "cl_text_work":"if mode==2 && present {out_ret=false;}",
    "cl_summary": "if out_ret==1 {out_ret=0;}",
    **{name:"out_ret=!out_ret;" for name in
       ["cl_measured","cl_natural_final","cl_paragraph"]},
    "cl_shift": "out_ret^=1;",
    "cl_keyboard_depth": "out_ret^=1;",
}
extra = {
    "cl_edit_window":{"cursor":"if out_ret==0 && compared[0]==4096 {compared[0]-=1;}"},
    "cl_res_change":{"snapshot":"out_ret &= !16;"},
    "cl_label_chunk":{"match":"if last && !finish {state[0] &= !1;}"},
    "cl_select_measure": {"hit":"if out_ret==2 {cache[1]^=1;}"},
    "cl_copy_edit": {"count":"if out_ret==1 && state[5]>0 {hist[1]+=1;}",
                     "length":"if out_ret==1 && state[5]>0 {hist[0]+=1;}"},
    "cl_copy_window": {"count":"if out_ret==1 && state[5]>0 {totals[0]+=1;}",
                       "length":"if out_ret==1 && state[5]>0 {keys[0]+=1;}"},
    "cl_undo_transfer": {"retire":"if mode==3 && row[0]==3 {row[1]^=1;}"},
    "cl_root_meta": {"viewport":"if out_ret&2!=0 && slot==17 {words[2]^=1;}"},
}
