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

fn select_options() {
    use exact_core::layout_seam::LayoutKind;
    for items in [
        vec![],
        vec![(true, "A", "B"), (true, "", "C"), (false, "", ""), (true, "D", "")],
        vec![(true,"",""),(true,"日","本"),(true,"日","本")],
        vec![(true,"AB\nCD","xy"),(false,"",""),(true,"🦊","")],
    ] {
        for current in ["","A","B","C","D","xy","xx","日","本","🦊"] {
            for (kind,native,live) in [(LayoutKind::Select,true,true),(LayoutKind::Text,true,true),
                (LayoutKind::Select,false,true),(LayoutKind::Select,true,false)] {
                let mut s = vec![kind as u32,native as u32,live as u32,current.len() as u32,items.len() as u32];
                for &(present,t,r) in &items {
                    s.extend([present as u32,t.len() as u32,r.len() as u32]);
                }
                s.extend(current.bytes().map(u32::from));
                for &(_,t,r) in &items {
                    s.extend(t.bytes().chain(r.bytes()).map(u32::from));
                }
                emit(21,&s,&exact_core_layout::option_case(kind,native,live,current,&items));
            }
        }
    }
}

fn reservations() {
    for end in [3,4] {
        for values in [["日本", "文字", "🔖"], ["a", "a", "b"], ["", "", "x"]] {
            let mut s = Vec::new();
            for (slot,op,text) in [(7,0,""),(7,1,""),(7,2,values[0]),(7,2,values[0]),
                (320,2,"third"),(2,2,"first"),(0,3,""),(320,2,values[1]),(2,1,""),
                (7,2,values[2]),(0,end,""),(7,0,""),(7,0,""),(320,1,""),(2,1,""),
                (0,4,""),(99,2,"missing")] {
                s.extend([slot,op,text.len() as u32]);
                s.extend(text.bytes().map(u32::from));
            }
            emit(22,&s,&exact_core_layout::reservation_trace(&s));
            emit(25,&s,&exact_core_layout::reservation_trace(&s));
        }
    }
}

fn payloads() {
    for mode in [2,3] {
        for size in [1,9,63,64] {
            let mut src=vec![mode];
            for i in 0..size {
                let mut row=[i%9,i+3,50-i%50,0,0,0,0,0];
                match row[0] {
                    0=>{row[5]=i%8;if i%2!=0 {row[3]=i+1;row[4]=13;}},
                    2=>{row[5]=4*(i%4);if i%4>=2 {row[6]=i*65535;row[3]=i+1;}row[7]=i%17;},
                    4=>{row[6]=i*65535;row[3]=i+1;},
                    7|8=>{row[1]=0;row[2]=0;row[3]=i*2;row[4]=1;if row[0]==7 {row[7]=i%17;}},
                    _=>(),
                }
                src.extend(row);
            }
            emit(23,&src,&exact_core_layout::payload_trace(&src));
        }
    }
}
