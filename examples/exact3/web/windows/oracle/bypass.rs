// ABI smoke inputs deliberately have non-default answers or observable writes.
// Run once normally, then return early from one generated binding at a time.
include!(env!("CHECKED_BINDINGS"));
use ffi::*;
fn main() {
    let x=u32::MAX;
    assert_eq!(web_window_page_source(&[8,0,0,0,0,40],&[0],&[0;5],&[5,1,0,0]).unwrap(),-2);
    let shell=[4,x,x,0,0,0,0,0, 1,0,x,0,0,1,0,0];
    assert_eq!(web_resource_navigation_shell(0,&shell,&[],&[],&[0,51,0,0,0],&[],&[],&[],&[],&[]).unwrap(),1);
    let shape=[1,x,x,0,0,1,0,0,1,0,x,0,1,1,0,1];
    let columns=[0,4,0,6,1,0,7,6,6,1];
    let mut live=[0;2];
    assert_eq!(web_height_scan(&shape,&[],&[],&columns,&[14,0,0,0],&[],&[],7,&mut live).unwrap(),3);
    let mut size=[0];
    let name=WebWindowsWord{start:0,size:1};
    assert_eq!(web_height_view(&shape,&[],&[],&columns,&[2,0,0,0,0,40,2,1,0,0,0,40],
        &live,&[1,1],&[4,7],&[name,name],b"a",&mut [0;2],&mut [0;2],&mut [0;12],
        &mut [0;4],&mut [0;2],&mut size).unwrap(),1);
    assert_eq!(size[0],1);
    let site=[4,x,x,0,0,1,0,1];
    let binds=[0,37,0,6,1];
    let event=[19,0,0,0];
    let body=[2,3,0,0,0,40];
    let mut owner=[0;10];
    owner[2]=x;
    assert_eq!(web_window_scope(&[10,0,0,40],4,0,&[],&[],&[],&mut [0;1],&mut [0;12]).unwrap(),2);
    let lazy=[6,x,0,0,0,0,0,1];
    assert_eq!(web_window_view_lazy(&lazy,&owner,&[0],&[],&event,&[0],&[],&[],&[],0,
        0,0,32768,true,&[10,0,0,40],&mut [0],&mut [0]).unwrap(),7);
    let list=[0,225,0,6,1];
    assert!(web_grouped_view_selected(&list).unwrap());
    assert_eq!(web_grouped_view(&site,&[],&[],&list,&[0,7],&[2,0,0,0,0,40],b"grouped",&[1],&[1,2,3,225,4],&mut [Default::default()],&mut []).unwrap(),1);
    assert_eq!(web_grouped_program(&site,&[],&[],&[],&[],&[],&[0,1,2],x,&mut [0;3]).unwrap(),3);
    let mut links=[WebWindowsLink::default()];
    assert_eq!(web_window_links(&site,&[],&[],&binds,&event,&[0;5],&mut links,&mut [],&mut [0]).unwrap(),1);
    assert_eq!(web_window_view_index(&site,&[],&[],&[],&mut [0;2],&mut [],&mut [0;4]).unwrap(),4);
    assert_eq!(web_window_view_events(&site,&event,&[0;5],&[],0,0,0,0,false).unwrap(),266240);
    assert_eq!(web_window_view_node(&site,&binds,&[],&[],&[37;6],&body,&[],0,&mut [0;7]).unwrap(),1);
    assert_eq!(web_window_view_summary(&site,&binds,&event,&[],&[]).unwrap(),6);
    assert_eq!(web_window_view_margin(&site,&binds,&body,0,37).unwrap(),3);
    assert_eq!(web_window_view_styles(&site,&binds,&[],&body,&[],0,&mut [0;3]).unwrap(),3);
    let word=WebWindowsWord{start:0,size:1};
    assert_eq!(web_height_words(b"x",&[word],&mut [0],&mut [0]).unwrap(),1);
    let mut table=[0;4];
    let mut nodes=[0,1,0,16,0,0,1,0,2,21,0,0];
    assert_eq!(web_height_resolve(&mut nodes,&[1,1],&mut table).unwrap(),1);
    assert_eq!(web_height_schedule(&table,&mut [0;2]).unwrap(),1);
    assert_eq!(web_height_match(&[-0.],&[word],&[0.]).unwrap(),1);
    let mut targets=[WebWindowsTarget::default()];
    assert!(web_height_target(&mut targets,1,0,0,2).unwrap());
    assert_eq!(web_height_find_choice(&targets,&[3.],&[word,word],&[3.]).unwrap(),1);
    assert_eq!(web_height_selection(&[1, 0], false).unwrap(), 1);
    assert_eq!(web_window_literal(b"\x01\x01(", &mut [0]).unwrap(), 2);
    let mut bodies = [0; 2];
    assert_eq!(
        web_grouped_bodies(&[1, 3, 8, 1, 3, 8], &mut bodies).unwrap(),
        0
    );
    assert_eq!(bodies, [1, 1]);
    assert_eq!(web_grouped_decode(b"(", &mut [0; 3]).unwrap(), 3);
    let mut css=[0;32];
    assert_eq!(web_grouped_intern(b"-exact-grouped-symbol-width",0,2,1,&mut [0],&mut [0;2],&mut css).unwrap(),8);
    assert_eq!(&css[..8],b"1.415rem");
    let patch=WebWindowsPatch{offset:1,size:2,remove:0};
    assert_eq!(web_grouped_compact(&[1],&[patch],&mut [0;2],&mut [0;3],&mut []).unwrap(),1);
    let mut first=[0;2];
    assert_eq!(web_grouped_sites(&[1,1],&mut first).unwrap(),1);
    assert_eq!(web_grouped_media(&[],&[],&[2,1],&[],&mut first).unwrap(),0);
    assert_eq!(first,[0,1]);
    let none = u32::MAX;
    let link = WebWindowsLink {parent:none,arm:none,kind:4};
    let mut slots = [WebWindowsEntry::default();2];
    let row=WebWindowsEntry{site:1,flags:9,..Default::default()};
    assert!(web_window_store(&mut slots,0,&row).unwrap());
    assert_eq!(slots[0],row);
    assert!(!web_window_store(&mut slots,1,&row).unwrap());
    assert!(web_window_publish(&mut slots,1,3,4,&[7,9,8,1,0,7],1,22,33).unwrap());
    assert_eq!(slots[1].flags,0x700009);
    assert_eq!(web_window_find(&slots,3).unwrap(),2);
    assert_eq!(web_window_mixed(&slots).unwrap(),!9);
    assert_eq!(web_window_candidates(&[link],&mut [0]).unwrap(),1);
    assert_eq!(web_window_chain(&[link,link],&[],&slots,1,none,2,&mut []).unwrap(),1);
    assert_eq!(web_window_visible(32.,0.,true,200).unwrap(),1);
    let mut rows = [0; 16];
    let mut ids = [0; 8];
    let mut out = [0; 3];
    let regions = [0, none, 0, 1, none];
    assert_eq!(
        web_window_index(&[none, none, none, 0, 1, 0, 0, none], &[0], &mut rows).unwrap(),
        16
    );
    assert_eq!(
        web_window_root(0, none, &rows, &regions, &[0], &mut ids, &mut out).unwrap(),
        1
    );
    assert_eq!(out, [0, 0, 1]);
    assert_eq!(
        web_window_walk(1, 0, &rows, &regions, &[0], &mut ids, &mut out).unwrap(),
        2
    );
    assert_eq!(&out[..2], &[2, 0]);
    let mut bytes = [0u8; 65536];
    let mut words = [0u32; 16];
    let mut state = [0u64; 4];
    let mut data = [0.; 256];
    assert_eq!(web_window_cold_count(32., 0., 200).unwrap(), 31);
    assert!(web_grouped_selected(&[225]).unwrap());
    assert_eq!(
        web_grouped_symbol_mark(b"symbol:sf/checkmark", true, false).unwrap(),
        2
    );
    assert_eq!(web_grouped_row(7, 1, &mut bytes).unwrap(), 3);
    assert_eq!(web_grouped_runs(&[]).unwrap(), -1);
    assert!(web_grouped_pointer_checks(true, false, false, &[]).unwrap());
    assert_eq!(web_grouped_admit(5, false).unwrap(), 2);
    assert_eq!(web_window_classify(1, &[0], &[], &[0, 1], 32).unwrap(), 7);
    assert_eq!(web_window_lazy_node(1,0,&[0],&[170]).unwrap(),257);
    assert_eq!(web_window_lazy_policy(1,0,0,&[],&[0],&[],&[0],true,b"\x0a\0\0(",&[0;4],32768).unwrap(),7);
    assert!(web_window_lazy_parent(true, false, false, true).unwrap());
    assert_eq!(web_margin_part(b"1%", true, &mut [WebWindowsDecimal::default()], &mut [0;806]).unwrap(), 7);
    assert_eq!(web_margin_default().unwrap().tag, 7);
    assert_eq!(web_margin_start_only(7).unwrap(), 15);
    assert_eq!(web_margin_uniform(15).unwrap(), 7);
    assert!(web_margin_nonzero(1, 1f64.to_bits(), 0).unwrap());
    assert_eq!(web_margin_parse(b"10%", &mut state).unwrap(), 7);
    assert!(web_reach_enabled(&[37]).unwrap());
    assert!(web_reach_admit(4, &[19], &[], &mut bytes).unwrap() > 0);
    assert!(web_reach_runtime(2, 0, 0, 0, &mut bytes).unwrap() > 0);
    assert!(web_window_runtime(6, 14, 0, 0, 0, &mut bytes).unwrap() > 0);
    let row = WebWindow {
        document: 1,
        ..Default::default()
    };
    assert_eq!(web_window_items(1, 0, 2, true).unwrap().margin, 2);
    assert_eq!(
        web_window_runtime_fields(1, 0x1800000, 0)
            .unwrap()
            .page_items_indexed,
        2
    );
    assert_eq!(web_window_flags(&row).unwrap(), 1);
    assert_eq!(web_window_selection(1).unwrap().document, 1);
    assert!(web_window_estimated(8).unwrap());
    assert!(web_window_selection_enabled(4).unwrap());
    assert_eq!(web_window_include_lazy(0, 1 << 20).unwrap(), 1 << 20);
    state.fill(0);
    assert!(web_window_merge(&mut state, 1, 0, 0, 0).unwrap());
    assert!(web_list_window_select(&mut state, 0, 0, 0, 0).unwrap());
    assert!(web_window_row_fields(0, 0, 32f64.to_bits(), &mut bytes).unwrap() > 0);
    assert_eq!(web_window_kept_ports(&[3], true).unwrap(), 3);
    assert!(web_window_contains(&[260], 0).unwrap());
    assert_eq!(web_window_summary(&[1, 6]).unwrap(), 7);
    assert!(web_grouped_emit(2, 1, &[], &[], &mut bytes).unwrap() > 0);
    assert!(web_height_releases(&[14]).unwrap());
    assert_eq!(
        web_height_drag_read(&[0, 0, 0, 5, 0, 0], false, &mut words).unwrap(),
        2
    );
    web_height_attributes(&[4, 3], 0, &mut words).unwrap();
    assert_eq!(words[0], 4);
    assert!(web_height_message(9, b"", &mut bytes).unwrap() > 0);
    assert_eq!(web_height_sample(100., 40., 1., 70., 0., 0.).unwrap(), 70.);
    assert!(web_height_spring(100., 40., 1., &mut state, &mut bytes).unwrap() > 0);
    assert_eq!(web_height_property(21, false).unwrap(), 2);
    assert_eq!(web_height_validate(false, false, &[]).unwrap(), 9);
    assert!(web_height_parse_error(2, b"hello", &mut bytes).unwrap() > 0);
    assert_eq!(
        web_window_route_restore(b"", 0, &mut words, &mut bytes).unwrap(),
        -3
    );
    assert!(web_window_route_error(1, &mut bytes).unwrap() > 0);
    assert!(web_window_ancestor(0, &[]).unwrap());
    let topology = [4, 0, 0, 1, 2, 1, 1, 1, 0, 0, 0];
    assert_eq!(
        web_window_pitch(
            &topology,
            &[37, 3, 0, 65537, 1, 80f64.to_bits()],
            &[],
            &mut state
        )
        .unwrap(),
        1
    );
    assert!(web_window_descendants(&[1, 0, 0, 0, 0, 0, 0]).unwrap() > 0);
    assert!(web_window_handlers(&[19, 0, 0], 0, 0, 0, false).unwrap() > 0);
    assert_eq!(
        web_transition_css(b"height", 0.12f64.to_bits(), b"ease", 0, false, &mut bytes).unwrap(),
        20
    );
    assert!(web_height_choice_declaration(2, b"height 0s", &mut bytes).unwrap() > 0);
    assert!(web_height_style(&[], b"", &mut bytes).unwrap() > 0);
    assert!(
        web_height_script(
            &[
                3,
                1,
                1,
                100f64.to_bits(),
                40f64.to_bits(),
                1f64.to_bits(),
                0
            ],
            &mut bytes
        )
        .unwrap()
            > 0
    );
    state.fill(0);
    web_grouped_metric(b"-exact-grouped-section-top", &mut state, &mut bytes).unwrap();
    assert_eq!(state[1], 24f64.to_bits());
    bytes.fill(0);
    web_grouped_operands(&[0, 2, 0, 5, 40, 0], &mut bytes).unwrap();
    assert_eq!(bytes[0], 2);
    assert_eq!(
        web_grouped_neutral(
            &[2, 0, 0, 0, 0, 40],
            &[0, 2, 0, 5, 40, 0],
            &state,
            &mut bytes
        )
        .unwrap(),
        10
    );
    assert_eq!(web_grouped_remap(&[1, 2], 5).unwrap(), 3);
    words.fill(0);
    motion_transitions_parse(b"height 120ms ease", &mut data, &mut words).unwrap();
    assert_eq!(words[2], 1);
}
