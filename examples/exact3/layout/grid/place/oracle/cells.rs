// Exercise the original private probe on exact batch boundaries and through
// both flow directions. Emit cell coordinates relative to the gathered origin.
pub fn cells() {
    fn case(
        first: [i64; 2], end: [i64; 2], span: [i64; 2], max: u32,
        minor: usize, auto: bool, locked: bool, candidate: Candidate,
        occupied: &[[i64; 2]], mark: bool,
    ) {
        let mut p = Placement::new(
            [0, 0], GridAutoFlow::default(), BoxChildren::new(NodeKey::default()), 1, Some(max),
        ).unwrap();
        p.first = first;
        p.end = end;
        p.occupied.origin = first;
        p.minor = minor;
        p.group = if auto { 2 } else { 1 };
        for &cell in occupied { p.occupied.set(cell); }
        let mut item = Item {
            node: NodeKey::default(), definite: [None; 2], start: [0, 0], span,
        };
        if locked { item.definite[minor] = Some(candidate.start[minor]); }
        let (code, next) = if mark {
            let mut c = candidate;
            let mut status = 0;
            for _ in 0..CELLS_PER_CHARGE {
                p.occupied.set(c.cell);
                if c.advance(span) { status = 1; break; }
            }
            (status, c)
        } else {
            match p.probe(candidate, item) {
                Ok(Phase::Probe(c)) => (0, c),
                Ok(Phase::Mark(c)) => (1, c),
                Err(LayoutRefusal::GridTrackLimit { maximum }) => {
                    assert_eq!(maximum, max as usize);
                    (2, candidate)
                }
                _ => unreachable!(),
            }
        };
        let mut wide = 0;
        while !p.occupied.clear_step() { wide += 1; }
        print!("cells");
        for x in first.into_iter().chain(end).chain(span)
            .chain([max as i64, minor as i64, auto as i64, locked as i64])
            .chain(candidate.start).chain(candidate.cell)
            .chain([mark as i64, code, wide]).chain(next.start).chain(next.cell)
        { print!(" {x}"); }
        for [x,y] in occupied { print!(" {} {}",x-first[0],y-first[1]); }
        println!();
    }
    for width in [0, 1, 2, 62, 63, 64, 65, 66, 127, 128, 513, 2000] {
        let cells: Vec<_> = (0..width).map(|c| [c,0]).collect();
        for start in [0, 64, 960] {
            case([0,0], [2000,1], [1,1], 4096, 0, true, false,
                 Candidate::new([start,0]), &cells, false);
        }
    }
    for span in [[1,1], [63,1], [64,1], [65,1], [8,8], [9,8], [1,65]] {
        for mark in [false, true] {
            case([-3,-7], [200,100], span, 4096, 0, true, false,
                 Candidate::new([60,-6]), &[], mark);
        }
    }
    for minor in 0..2 {
        for auto in [true, false] {
            for locked in [true, false] {
                for max in [4,5,6,7,4096] {
                    for start in [[-2,-3], [1,0], [2,1]] {
                        case([-2,-3], [3,2], [2,2], max, minor, auto, locked,
                             Candidate::new(start), &[[-2,-3],[-1,-3],[1,0],[2,1]], false);
                    }
                }
            }
        }
    }
    for mark in [true, false] {
        case([0,0], [128,8], [65,2], 4096, 0, true, false,
             Candidate{start:[0,0],cell:[64,0]}, &[[0,0],[1,0],[65,1],[65,1]], mark);
        case([0,0], [128,8], [65,2], 4096, 0, true, false,
             Candidate{start:[0,0],cell:[64,1]}, &[[0,0],[1,0],[65,1],[65,1]], mark);
    }
}
