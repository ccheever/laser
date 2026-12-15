// This companion uses the original module's private generators. Run the
// complete upstream gate separately, including its layout assertion.
#[test]
fn replay_http_inputs() {
    for rows in [false, true] {
        for n in SIZES {
            let mut app = App::new(n, rows);
            let equal = body(n, None, true);
            let c = calibrate(&app, &equal);
            println!("INPUT {rows} {n} calibration {} {}", c.bytes, c.ops);
            for target in [None, Some(0), Some(n / 2), Some(n - 1)] {
                let reply = body(n, target, true);
                let sample = minimum(|| {
                    let cap = app.refresh(rows);
                    let result = app.measure(|a| a.reply(cap, &reply));
                    if target.is_some() {
                        let cap = app.issue();
                        app.reply(cap, &equal);
                        app.present();
                    }
                    result
                });
                println!("INPUT {rows} {n} {target:?} {:?}", sample.input);
            }
            if rows {
                for i in [n / 2, n - 1] {
                    let collection = app.session.collection(app.parent).unwrap();
                    let id = collection.order().select_logical(i as u32).unwrap();
                    let move_one = KeyedReceipt {
                        base: collection.base(),
                        edits: vec![KeyedEdit::Move {
                            id,
                            dest_after_removal: i as u32 - 1,
                        }],
                    };
                    app.session.turn(|t| t.apply_keyed(move_one)).unwrap();
                    app.present();
                    assert_eq!(
                        app.session
                            .reader()
                            .child_order(app.parent)
                            .get(i as u32 - 1),
                        Some(id)
                    );
                }
                let cap = app.issue();
                let restore = app.reply(cap, &equal);
                app.present();
                println!("INPUT {rows} {n} restore {restore:?}");
            } else {
                let frame = app.detail();
                app.notes
                    .turn(&mut app.session, |notes, t| {
                        notes.type_note(t, frame, "Note 1x")
                    })
                    .unwrap();
                app.present();
                app.notes
                    .turn(&mut app.session, |notes, t| notes.back_from_note(t, frame))
                    .unwrap();
                app.present();
            }
            if n == 10_000 {
                for i in 0..7 {
                    let cap = app.issue();
                    let sample = app.measure(|a| {
                        let counts = a.reply(cap, &equal);
                        let source = a.session.collection(a.parent).unwrap();
                        for id in source.iter() {
                            black_box(source.row(id).unwrap().fields());
                        }
                        counts
                    });
                    println!("INPUT {rows} {n} walk {i} {:?}", sample.input);
                }
            }
        }
    }
}
