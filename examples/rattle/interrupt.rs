// @ref LLP 0050.001.005#trial-b--retire-a-request — each reply follows its request.
#[test]
fn interleaved_restarts() {
    fn exercise(events: &[usize]) {
        let mut s = Session::new(1).unwrap();
        let mut epoch = 0;
        let mut tickets: [Option<(u32, Ticket)>; 2] = [None, None];
        let mut latest = None;
        let mut height = 91;
        open(&mut s, LEFT, height);
        for &event in events {
            match event {
                0 | 1 => {
                    let t = s.request(LEFT).unwrap();
                    assert!(s.issued(LEFT, &t).unwrap());
                    tickets[event] = Some((epoch, t));
                    latest = Some(event);
                }
                2 | 3 => {
                    let id = event - 2;
                    let (issued, t) = tickets[id].as_ref().unwrap();
                    let value = 60 + id as u32;
                    let expected = if *issued != epoch {
                        Err(WrongSession)
                    } else if latest != Some(id) {
                        Ok(SUPERSEDED)
                    } else {
                        height = value;
                        Ok(APPLIED)
                    };
                    assert_eq!(s.redeem(LEFT, t, value), expected, "{events:?}");
                    let again = if expected == Ok(APPLIED) {
                        Ok(DUPLICATE)
                    } else {
                        expected
                    };
                    assert_eq!(s.redeem(LEFT, &t.clone(), 999), again);
                }
                _ => {
                    s.restart();
                    epoch += 1;
                    latest = None;
                    height = 91;
                    open(&mut s, LEFT, height);
                }
            }
            assert_eq!(s.height(LEFT), Ok(height), "{events:?}");
        }
    }
    fn visit(events: &mut Vec<usize>) -> usize {
        if events.len() == 5 {
            exercise(events);
            return 1;
        }
        let mut count = 0;
        for event in 0..5 {
            if events.contains(&event)
                || ((2..4).contains(&event) && !events.contains(&(event - 2)))
            {
                continue;
            }
            events.push(event);
            count += visit(events);
            events.pop();
        }
        count
    }
    assert_eq!(visit(&mut vec![]), 30);
}

// Separate, synchronous transfer model. Keep the two fields individually
// owned so the cancellation edge has a real moved allocation to restore.
#[test]
fn interrupted_move() {
    type Field = Option<Box<[u32; 4]>>;
    type Owner = [Field; 2];
    fn transfer(src: &mut Owner, dst: &mut Owner, cancel: bool) -> u32 {
        if src.iter().any(Option::is_none) || dst.iter().any(Option::is_some) {
            return 2;
        }
        let first = src[0].take();
        if cancel {
            src[0] = first;
            return 3;
        }
        *dst = [first, src[1].take()];
        1
    }
    let mut src = [Some(Box::new([0, 1, 2, 3])), Some(Box::new([0, 4, 5, 6]))];
    let mut dst = [None, None];
    let snapshot = |o: &Owner| o.each_ref().map(|f| f.as_ref().map(|v| (v.as_ptr(), **v)));
    let original = snapshot(&src);
    for _ in 0..2 {
        assert_eq!(transfer(&mut src, &mut dst, true), 3);
        assert_eq!(snapshot(&src), original);
        assert_eq!(snapshot(&dst), [None; 2]);
    }
    assert_eq!(transfer(&mut src, &mut dst, false), 1);
    assert_eq!(transfer(&mut src, &mut dst, false), 2);
    assert_eq!(snapshot(&dst), original);
    assert_eq!(snapshot(&src), [None; 2]);
}
