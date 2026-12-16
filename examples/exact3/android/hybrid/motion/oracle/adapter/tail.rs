    fn append(b: &mut Vec<u8>, op: u32, row: &[u32], text: &[u8]) -> u32 {
        let at = b.len();
        b.resize(at + 29 + text.len(), 0);
        let result = k::ah_gesture_tail(op, row, text, &mut b[at..]).unwrap();
        assert!(result >= 0);
        b.truncate(at + result as u32 as usize);
        (result >> 32) as u32
    }
    let events: Vec<_> = gesture_updates
        .iter()
        .map(|(id, _)| *id)
        .chain(removed_gestures.iter().copied())
        .chain(removed.iter().copied())
        .collect();
    let lengths: Vec<_> = gesture_updates
        .iter()
        .map(|(_, s)| u32::try_from(s.len()).unwrap())
        .collect();
    let (ids, _) = node_index(gesture_nodes, &events);
    let mut flags: Vec<_> = ids
        .iter()
        .map(|&id| u32::from(gesture_nodes.contains(id)))
        .collect();
    match k::ah_gesture_members(whole, &ids, &events, &lengths, &mut flags).unwrap() {
        1 => {
            for (&id, &flag) in ids.iter().zip(&flags) {
                if flag & 2 != 0 {
                    prev_gesture_styles.remove(&id);
                }
            }
        }
        2 => prev_gesture_styles.clear(),
        _ => unreachable!(),
    }
    gesture_nodes.publish(&ids, &flags);
    let (live, _) = node_index(gesture_nodes, &[]);
    #[cfg(exact_native)]
    let reorders: Vec<_> = snapshot.rows::<exact_scene::Reorder>().values().collect();
    #[cfg(not(exact_native))]
    let reorders: [(); 0] = [];
    let counts = [
        lengths.len(),
        removed_gestures.len(),
        live.len(),
        reorders.len(),
    ]
    .map(|n| u32::try_from(n).unwrap());
    let mut st = [0; 3];
    let mut wrote = false;
    let mut style_count = 0;
    loop {
        let op = k::ah_gesture_section(&mut st, &counts, wrote).unwrap();
        wrote = false;
        let i = st[1] as usize;
        match op {
            1 => {
                append(buf, 0, &counts[..1], &[]);
            }
            2 => {
                let (id, spec) = &gesture_updates[i];
                append(buf, 1, &[*id], spec.as_bytes());
            }
            3 => {
                append(buf, 0, &counts[1..2], &[]);
            }
            4 => {
                append(buf, 2, &[removed_gestures[i]], &[]);
            }
            5 => {
                style_count = buf.len();
                append(buf, 0, &[0], &[]);
            }
            6 => {
                #[cfg(exact_native)]
                {
                    let id = live[i];
                    let Some((g, _)) = snapshot.row::<crate::Gesture>(id) else {
                        continue;
                    };
                    let values =
                        [g.tx, g.ty, g.scale, g.rotate, g.opacity, g.height].map(f32::to_bits);
                    let prev = prev_gesture_styles.get(&id).unwrap_or_default();
                    let mut row = [0; 16];
                    row[0] = id;
                    row[1] = g.style_mask as u32;
                    row[2..8].copy_from_slice(&values);
                    row[8] = whole as u32;
                    row[9] = prev.0.into();
                    row[10..].copy_from_slice(&prev.1);
                    let at = buf.len();
                    wrote = append(buf, 3, &row, &[]) == 3;
                    if wrote {
                        prev_gesture_styles.insert(id, (buf[at + 4], values));
                    }
                }
            }
            7 => {
                assert_eq!(
                    k::ah_gesture_tail(0, &st[2..], &[], &mut buf[style_count..][..4]).unwrap(),
                    4
                );
            }
            8 => {
                append(buf, 0, &counts[3..], &[]);
            }
            #[cfg(exact_native)]
            9 => {
                let (r, s) = reorders[i];
                append(
                    buf,
                    4,
                    &[
                        r.node,
                        r.role as u32,
                        r.flags as u32,
                        r.parent_list,
                        r.row_node,
                        r.index,
                        r.id_len,
                    ],
                    s.as_bytes(),
                );
            }
            10 => break,
            _ => unreachable!(),
        }
    }
