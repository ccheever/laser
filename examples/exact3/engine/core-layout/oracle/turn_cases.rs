fn turns() {
    use exact_core::layout_seam::LayoutKind;
    use exact_core_layout::{
        box_policy, end_trace, frame, observation, reservation, root_words, select_case, trace,
        unmount_trace,
    };
    for n in [0, 1, 31, 32, 33, 64, 65, 128, 150] {
        for rollback in [true, false] {
            let spent = if rollback { u32::MAX - 1 } else { 7 };
            emit(
                11,
                &[n, rollback as u32, spent],
                &end_trace(n, rollback, spent),
            );
        }
    }
    for n in [0, 1, 8, 9, 64, 65, 128, include!("wide.in")] {
        emit(12, &[n], &unmount_trace(n));
    }
    for mask in 0..4 {
        emit(13, &[mask], &root_words(mask));
    }
    let mut ops = vec![0, 2];
    ops.extend([1; 131]);
    ops.extend([2; 132]);
    emit(14, &ops, &trace(&ops));
    for k in LayoutKind::ALL {
        for pos in [0, 2] {
            let i = k as u32;
            let x = i % 5;
            let y = (i / 5) % 5;
            emit(
                15,
                &[i, pos, x, y],
                &box_policy(i, pos as u8, x as u16, y as u16),
            );
        }
    }
    for (x, y) in [(5, 0), (0, 5)] {
        emit(15, &[0, 0, x, y], &box_policy(0, 0, x as u16, y as u16));
    }
    for base in [-1, 0, 3, 25, 26] {
        let s = [1, 17, 18, 20, 25, base as u32, 100];
        emit(16, &s, &frame(&s));
    }
    let s = [0, 17, 18, 20, 25, 4, 100];
    emit(16, &s, &frame(&s));
    for y in [-5, 0, 50, 55, 60, 70, 80, 90] {
        for policy in [16, 32] {
            let s = [100, y as u32, 30, 20, policy, 11];
            emit(17, &s, &observation(&s));
        }
    }
    for k in [
        LayoutKind::Text,
        LayoutKind::AbsentText,
        LayoutKind::Container,
        LayoutKind::Field,
        LayoutKind::Select,
    ] {
        for (same, caption, key) in [
            (false, false, true),
            (false, true, false),
            (true, false, true),
            (false, false, false),
        ] {
            emit(
                18,
                &[k as u32, same as u32, caption as u32, key as u32],
                &[reservation(k, same, caption, key)],
            );
        }
    }
    for text in ["", "foo", "abc\nz", "日本語"] {
        for min in [0, 8000] {
            let [widest, width] = select_case(min, text);
            emit(19, &[min as u32, widest], &[width]);
        }
    }
}
