// The queue cases come from CoreEngine::post, run, take_posted and restore_posted.
mod k { include!(env!("CE_POSTED_BINDINGS")); }
use k::*;

fn item(id: u32) -> CeQueuedInput {
    CeQueuedInput {
        event: id,
        arrival_ms: !u64::from(id),
        present: 1,
        secure: (id & 1) as u8,
        captured: ((id >> 1) & 1) as u8,
        arrival: id + 100,
        wake: id * 3,
        order: id & 3,
        worker_ms: u64::from(id) << 40,
    }
}

fn main() {
    let empty = CeQueuedInput::default();
    let mut rows = [empty; 16];
    let mut ring = ce_ring_new().unwrap();
    let mut count = 0;
    for line in include_str!(env!("CE_POSTED_CASES")).lines() {
        let Some(s) = line.strip_prefix("[\"queue\",") else { continue };
        let v: Vec<u32> = s.trim_end_matches(']').split(',').map(|x| x.parse().unwrap()).collect();
        let [kind, id, result, len] = v[..] else { panic!() };
        match kind {
            0 => {
                let slot = ce_ring_vacancy(ring).unwrap();
                let grant = ce_ring_post(&mut ring, &mut rows, &item(id)).unwrap();
                assert_eq!(grant, slot);
                assert_eq!(result, if grant != 0 { 3 } else { 4 });
                if grant != 0 { assert_eq!(rows[(grant-1) as usize], item(id)); }
            }
            1 => {
                let slot = ce_ring_slot(ring, 0).unwrap();
                let taken = ce_ring_take(&mut ring, &mut rows).unwrap();
                assert_eq!(taken, if result == 6 { empty } else { item(id) });
                if slot != 0 { assert_eq!(rows[(slot-1) as usize], empty); }
            }
            2 => assert_eq!(ce_ring_read(ring, &rows, result).unwrap(), item(id)),
            _ => panic!(),
        }
        assert_eq!(ring.count, len);
        assert_eq!(ce_ring_read(ring, &rows, len).unwrap(), empty);
        count += 1;
    }
    assert!(count > 0);
    for bad in [item(0), CeQueuedInput { order: 4, ..item(1) }] {
        let before = (ring, rows);
        assert_eq!(ce_ring_post(&mut ring, &mut rows, &bad).unwrap(), 0);
        assert_eq!(before, (ring, rows));
    }
    for (head, len, size) in [(0, 0, 15), (16, 0, 16), (0, 17, 16)] {
        let mut bad = CeInputRing { head, count: len };
        let before = (bad, rows);
        if size == 16 {
            assert_eq!(ce_ring_slot(bad, 0), Err(LaserError::ContractViolation));
            assert_eq!(ce_ring_vacancy(bad), Err(LaserError::ContractViolation));
        }
        let short = &mut rows[..size];
        assert_eq!(ce_ring_post(&mut bad, short, &item(2)), Err(LaserError::ContractViolation));
        assert_eq!(ce_ring_take(&mut bad, short), Err(LaserError::ContractViolation));
        assert_eq!(ce_ring_read(bad, short, 0), Err(LaserError::ContractViolation));
        assert_eq!(before, (bad, rows));
    }
    println!("{count}");
}
