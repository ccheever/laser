// Exercise the actual generated Rust entry points. A zero answer with
// unchanged output buffers must be distinguishable from the K result.
fn main() {
    assert_eq!(la_graph_payload_status(true, true, 0, 0, 0).unwrap(), 1);
    let mut slots = [0; 14];
    let mut rows = [0; 52];
    let mut fifo = [0; 10];
    let some = 1u64 << 32;
    assert!(la_graph_init(&mut slots, &mut fifo).unwrap());
    let mut values = [0; 7];
    assert_eq!(la_graph_values(&[1, 19, 12], &mut values).unwrap(), 1);
    assert_eq!(values[0], 19);
    let mut input = [0; 26];
    assert_eq!(
        la_graph_publish(&mut slots, &mut rows, &input, &[], 0).unwrap(),
        0
    );
    input[4] = 1;
    assert_eq!(
        la_graph_publish(&mut slots, &mut rows, &input, &[], 0).unwrap(),
        1
    );
    assert_eq!(la_graph_count(&slots).unwrap(), 2);
    assert!(la_graph_live(&slots, 1).unwrap());
    assert!(la_graph_copy(&slots, &rows, 1, &mut input).unwrap());
    assert_eq!(input[4], 1);
    assert!(la_graph_previous(&mut slots, &rows, &[1, 0, 0, some], &mut [0]).unwrap());
    assert_eq!(la_graph_slot(&mut slots, &mut fifo, 2, 0).unwrap(), 1);
    assert!(la_graph_hold_chunk(&mut slots, &[0]).unwrap());
    let mut pairs = [0; 2];
    assert_eq!(la_fragment_arena_references(&slots, &mut pairs).unwrap(), 2);
    assert_eq!(pairs, [3, some | 1]);
    let mut holds = [0; 6];
    assert_eq!(
        la_graph_acquire(&[3, 0, 0, 0, 0, 0, 0], &mut holds).unwrap(),
        1
    );
    assert_eq!(holds[0], 2 * some + 3);
    assert!(la_graph_normalize_space(&[0; 44], &mut [0; 37]).unwrap());
    assert!(la_graph_later(true, 9).unwrap());
    let mut handles = [0; 4];
    assert_eq!(la_graph_handle(&mut handles).unwrap(), 0);
    assert_eq!(la_graph_handle(&mut handles).unwrap(), 1);
    assert!(la_graph_recycle(&mut handles, 0).unwrap());
    assert_eq!(la_graph_chunk_next(0, 2).unwrap(), 1);
    assert_ne!(
        la_graph_first_chunk(&mut [0; 192], &mut [0; 512], 1, 1).unwrap(),
        0
    );
    assert_eq!(la_graph_flags(&mut [0; 6], 1, 0, 9, 0, true).unwrap(), 1);
    let mut table = [0; 8];
    assert!(la_graph_reindex_rows(&mut table, 7).unwrap());
    assert_eq!(
        la_graph_columns(
            &mut slots,
            &rows,
            &mut fifo,
            &mut table,
            &[1, 0, some + 7, 0, 0, 0, 0],
            &[0],
            &[]
        )
        .unwrap(),
        1
    );
    assert_eq!(la_graph_containers(&table, &mut [0]).unwrap(), 1);
    assert_eq!(la_graph_column_step(&mut [0; 2], 0, 0).unwrap(), 3 * some);
    let mut cache = [0; 132];
    assert!(la_graph_new_cache(&mut cache, 0).unwrap());
    assert!(la_graph_observed(1, 1, true, 2).unwrap());
    assert!(
        la_graph_cache(
            &mut slots,
            &rows,
            &mut fifo,
            &mut cache,
            &[7, 0, 0, 0, 0, 0, 0],
            &mut [0; 2]
        )
        .unwrap()
    );
    assert!(la_graph_cache_read(&cache, &[5, 0], &mut [0; 2]).unwrap());
    assert_eq!(la_graph_queue(&mut fifo, 1, 7, 2, 0).unwrap(), 1);
    assert_eq!(la_graph_next(&fifo, 1).unwrap(), 7 * some + 2);
    assert_eq!(la_graph_request(&fifo, &mut [0], 1).unwrap(), 7 * some + 2);
    assert!(la_graph_grow_queue(&fifo, &mut [0; 16]).unwrap());
    assert!(la_graph_dispatch(&mut slots, &rows, &mut fifo, 0, 0, &[]).unwrap());
    assert!(la_graph_poll_ready(1, true, &fifo).unwrap());
    assert_eq!(
        la_graph_poll_done(1, some + 11, 0, 0, &mut fifo).unwrap(),
        some + 11
    );
    assert!(la_graph_retire_lines(&mut fifo, some + 1).unwrap());
    let mut calc = [0; 113];
    assert_eq!(la_graph_calc(&mut calc, 1.0f64.to_bits(), 0).unwrap(), 0);
    assert_eq!(calc[0], 1);
    let mut m = [0; 920];
    let mut h = [0; 8192];
    let mut reply = [0; 16];
    assert!(la_graph_tree_edit(&mut m, &mut h, &calc, &[0, 1], &[], &mut reply).unwrap());
    let mut args = [0; 13];
    args[0] = 7;
    assert!(la_graph_tree_edit(&mut m, &mut h, &calc, &args, &[], &mut reply).unwrap());
    assert!(la_graph_tree_view(&m, reply[0], &mut [0; 9]).unwrap());
}
