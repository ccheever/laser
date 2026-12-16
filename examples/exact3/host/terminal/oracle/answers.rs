// Fixed answers from the reference examples and direct probes. This test
// supplements the original Cargo tests, whose counts stay separate.
#[allow(dead_code)]
mod k {
    include!(env!("TERM_BINDINGS"));
}
use k::*;

#[test]
fn answers() {
    let mut buf = [0; 256];
    let n = term_color_write(24, 0xff0000, false, &mut buf).unwrap();
    assert_eq!(&buf[..n as usize], b"38;2;255;0;0;");
    assert_eq!(term_keys_key_parse(b"Enter").unwrap(), 1);
    let mut st = [0; 23];
    assert_eq!(
        term_keys_window(&mut st, &mut [0; 4], b"\xc3\xa9", 0, 1).unwrap(),
        1 << 32
    );
    st[0] = 1;
    assert!(term_keys_interaction(&st).unwrap());
    assert_eq!(term_measure_natural("界".as_bytes()).unwrap(), 2);
    assert_eq!(term_measure_offer(0, 2, 40.).unwrap(), 0x100000005);
    let mut ends = [0; 2];
    assert_eq!(
        term_measure_scan(b"ab", false, true, &mut [0; 6], &mut ends).unwrap(),
        2
    );
    assert_eq!(ends, [1, 2]);
    assert_eq!(term_measure_part(b"x", false, &mut [0; 4]).unwrap(), 1);
    assert_eq!(
        term_measure_flow(&[1, 1, 97], 1, true, false, true, &mut [0; 10], &mut [0; 3]).unwrap(),
        1
    );
    let mut dims = [0.0; 3];
    assert!(term_measure_totals(&[2], &mut [0; 2], &mut dims).unwrap());
    assert_eq!(dims, [16.0, 16.0, 16.0]);

    let mut cells = [0; 8];
    assert!(term_paint_field(b"x", &[1], &[1], 2, false, false, &mut cells).unwrap());
    assert_eq!(cells, [0, 0, 1, 0, 0, 1, 0, 2]);
    let mut draw = [0; 10];
    assert_eq!(
        term_paint_layout(
            b"x",
            2,
            false,
            false,
            false,
            true,
            1,
            &[2, 1, 2, 1, 2, 1, 2, 1],
            &mut [0],
            &mut [0; 6],
            &mut draw
        )
        .unwrap(),
        2
    );
    assert_eq!(draw, [1, 3, 1, 10, 2, 1, 0, 1, 1, 0]);
    let mut then = [0; 2];
    assert!(term_host_commit_presented(8, &[1], &[7], &[0, 1], &mut [0; 2], &mut then).unwrap());
    assert_eq!(then, [8, 7]);
    let mut table = [TermShown::default(); 2];
    assert!(term_host_publish(&[], 8, &[1, 3], &[], &mut table).unwrap());
    assert_eq!(term_host_armed(&table, 3).unwrap(), 1);
    assert_eq!(term_host_armed(&[], 3).unwrap(), 0);
    assert_eq!(table[0].frame, 8);
    assert!(!term_host_publish(&[], 9, &[1, 2], &[], &mut table[..1]).unwrap());
    let mut data = [0; 3];
    let mut ends = [0];
    assert!(term_grid_link_valid(b"abc").unwrap());
    assert_eq!(term_grid_intern(b"abc", &[], &[]).unwrap(), 0x100000001);
    assert_eq!(
        term_grid_save_link(b"abc", &mut data, &mut ends).unwrap(),
        0x100000001
    );
    assert_eq!(term_grid_url(&data, &ends, 1).unwrap(), 3);
    assert_eq!(data, *b"abc");
    assert_eq!(term_raster_scalar(65).unwrap(), 0x1000041);
    let mut cell = [0; 6];
    assert_eq!(
        term_raster_cells(&[0, 0, 1, 1, 0, 0, 1, 1], 1, 1, &[0; 12], &mut cell).unwrap(),
        6
    );
    assert_eq!(cell, [0, 0, 0x1000020, 0x1000000, 0x1000000, 0]);
    let key = TermKey { at: 0, size: 2 };
    let mut ids = [0];
    assert!(term_key_indices(b"aa", &[key, key], &[key], &mut [0; 4], &mut ids).unwrap());
    assert_eq!(ids, [2]);
    assert_eq!(term_paint_vertical(&[0, 0, 1, 0], 0, false).unwrap(), 1);
    assert_eq!(
        term_input_move(
            b"xy",
            b"End",
            0,
            false,
            false,
            false,
            0,
            &mut [0; 2],
            &mut [0; 6]
        )
        .unwrap(),
        2
    );
    let mut cost = [7];
    assert_eq!(
        term_image_cache(
            b"aa",
            &[key],
            &[],
            &mut [7, 0, 2],
            &mut cost,
            0,
            1,
            false,
            &mut [0; 2],
            &mut [0],
            &mut [0]
        )
        .unwrap(),
        1
    );
    assert_eq!(cost, [0]);
    assert_eq!(term_reload_keys(b"aa", &[key; 4]).unwrap(), 1);
    assert_eq!(
        term_inline_history(1, 0, 0, 2, true, 0, b"id", &mut [0; 2], &mut [0; 2]).unwrap(),
        0x100000002
    );
    assert_eq!(term_vt_trim(b"abc ").unwrap(), 3);
    let mut line = [0; 4];
    let mut offset = [0];
    assert_eq!(
        term_vt_store(b"abc ", 0, &mut line, &mut offset).unwrap(),
        4
    );
    assert_eq!(term_vt_since(&line, &offset, 0, &mut [0; 4]).unwrap(), 4);
    assert_eq!(&line, b"abc\n");
    assert_eq!(
        term_handlers_find(b"GET", b"/", b"GET/", &[3, 4]).unwrap(),
        1
    );
    assert_eq!(
        term_handlers_reply(
            b"GET",
            b"/",
            b"GET/",
            &[3, 4],
            b"a",
            &[TermResponse {
                status: 200,
                at: 0,
                size: 1
            }],
            &mut buf
        )
        .unwrap(),
        (65736u64 << 32) | 1
    );
    let x = i32::MAX;
    assert!(term_grid_cell_rect_overflows(x, 0, 1, 1, x, 0).unwrap());
    // A vertical sum can fail before the horizontal difference.
    assert_eq!(
        term_grid_intersect_fault(i32::MIN, x, 0, 1, 1, 0, 0, 1).unwrap(),
        1
    );
    assert_eq!(
        term_grid_intersect_fault(i32::MIN, x, 0, 0, 1, 0, 0, 1).unwrap(),
        2
    );
    let overflow = [x, 0, 1, 1];
    assert!(term_pointer_overflows(&[], &[], &overflow, x, 0).unwrap());
    assert!(!term_pointer_overflows(&[0, 0, 3, 1], &[], &overflow, x, 0).unwrap());

    assert_eq!(term_image_protocol(b"kitty", false, b"", b"").unwrap(), 1);
    let n = term_image_write(1, &[0], 23, 10, &mut buf).unwrap();
    assert_eq!(
        &buf[..n as usize],
        b"\x1b_Ga=T,f=100,c=23,r=10,C=1,m=0;AA==\x1b\\"
    );
    let mut remove = [0];
    assert_eq!(
        term_image_evict(&[2, 1, 2], 2, 0, 1, false, &mut [0], &mut remove).unwrap(),
        1
    );
    assert_eq!(remove, [1]);

    let mut faults = [0];
    assert_eq!(term_ibex_finish(&mut faults, 2, true).unwrap(), 2);
    assert_eq!(faults, [1]);
    assert_eq!(term_ibex_next(&mut faults, 1, true, false).unwrap(), 2);
    let n = term_ibex_message(true, b"bad", &mut buf).unwrap();
    assert_eq!(&buf[..n as usize], b"init ibex3: bad");
    assert_eq!(term_surface_pixel_format_parse(b"rgb").unwrap(), 1);
    assert_eq!(term_surface_scale_fit_parse(b"contain").unwrap(), 1);
    assert_eq!(term_surface_raster_mode_parse(b"braille").unwrap(), 4);
    let mut need = [0];
    assert_eq!(term_surface_frame(2, 3, 4, 23, &mut need).unwrap(), 3);
    assert_eq!(need, [24]);
    let n = term_surface_error(0, 1, 3, 0, 0, 2, &mut buf).unwrap();
    assert_eq!(
        &buf[..n as usize],
        b"pixel frame width and height must be > 0"
    );

    let mut step = [0];
    let n = term_unix_guard(&mut step, true, true, &mut buf).unwrap();
    assert_eq!(&buf[..n as usize], b"\x1b[?1049h\x1b[2J\x1b[H");
    assert_eq!(step, [1]);
    let mut span = [0; 2];
    let reply = b"\x1b]11;rgb:0/0/0\x07";
    assert_eq!(term_unix_osc11(reply, &mut span).unwrap(), 1);
    assert_eq!(span, [0, reply.len() as u32]);
    let mut dims = [0; 4];
    assert!(term_unix_size(true, 100, 2, 100, 24, &mut dims).unwrap());
    assert_eq!(dims, [100, 2, 1, 12]);
    assert_eq!(term_unix_reply(&mut reply.to_vec()).unwrap(), 1 << 32);
    let mut fifo = [0; 17];
    assert_eq!(term_inline_pending(&mut fifo, true, 3).unwrap(), 1);
    assert_eq!(
        term_inline_pending(&mut fifo, false, 9).unwrap(),
        0x100000005
    );
    assert_eq!(fifo, [0; 17]);
    let n = term_inline_cursor(4, 1, 0, 0, 0, false, false, false, true, &mut buf).unwrap();
    assert_eq!(n, 6);
    assert_eq!(&buf[..6], b"\x1b[2B\r\n");
    assert_eq!(term_paint_color(0xff00ff, 0, true).unwrap(), 0xff00);
    assert_eq!(term_reload_resolve(&[2, 1]).unwrap(), 2);
    assert_eq!(term_vt_collect(1, 7, 4).unwrap(), 8589934596);
    assert_eq!(term_vt_queries(b"\x1b[6n").unwrap(), 1);
    assert_eq!(
        term_host_scroll(20., 4., 10., 0., 100., b"center").unwrap(),
        17.
    );
}
