// Drive the same answers as replay.lsrk through the generated session ABI.
fn drive(steps: usize, v: &[i64]) {
    let count = usize::try_from(v[0]).unwrap();
    let mut s = host::Session::new(2).unwrap();
    s.create(0).unwrap();
    s.create(1).unwrap();
    let gap = i32::try_from(v[1]).unwrap();
    let basis = i32::try_from(v[3]).unwrap();
    let lower = i32::try_from(v[4]).unwrap();
    let upper = i32::try_from(v[5]).unwrap();
    let align = u32::try_from(v[7]).unwrap();
    assert!(s
        .init(
            0,
            0,
            v[0],
            gap,
            v[2] != 0,
            basis,
            lower,
            upper,
            v[6] != 0,
            align
        )
        .unwrap());
    assert!(s.options(0, v[8] as u8, 0, v[9] as u8, 0, v[0]).unwrap());
    let mut pos = 11 + count * 10;
    let mut r = [0; 6];
    for j in 0..steps {
        let mut line = [-1i64];
        let mut data = [0; 14];
        let (cyclic, delta, refused) = if s.request_line(0, &mut line).unwrap() {
            assert_eq!(line[0], i64::try_from(j).unwrap());
            let i = 11 + j * 10;
            let x = &v[i..i + 10];
            data = [
                x[0],
                x[1],
                0,
                0,
                x[2],
                x[3],
                if x[2] == 5 { x[3] } else { 0 },
                0,
                x[4],
                x[5],
                x[6],
                0,
                0,
                0,
            ]
            .map(|n| n as u64);
            assert!(s.append(1, &data).unwrap());
            (x[7] != 0, x[8], x[9] != 0)
        } else {
            assert!(j >= count);
            (false, 0, false)
        };
        assert!(s
            .step(
                0,
                v[10].try_into().unwrap(),
                &data,
                2,
                delta,
                cyclic,
                refused,
                &mut r
            )
            .unwrap());
        assert_eq!(r[0] + 4 * r[4] + 8 * r[1], v[pos] as u64);
        pos += 1;
        if r[0] == 0 {
            assert!(refused && j + 1 == steps && pos == v.len());
            return;
        }
        if r[0] == 2 {
            let a = v[pos].try_into().unwrap();
            let b = v[pos + 1].try_into().unwrap();
            let need = s.need(0, a, b).unwrap();
            assert_eq!(i64::from(need), v[pos + 2]);
            assert_eq!(i64::from(s.intrinsic(0, a, b).unwrap()), v[pos + 3]);
            if need != 0 {
                let mut c = [0; 13];
                for k in 0..11 {
                    c[k] = v[pos + 4 + k] as u64;
                }
                assert!(s.contribute(0, a, b, &c).unwrap());
            }
            pos += 15;
        }
    }
    assert_eq!(r[0], 3);
    assert_eq!(
        [r[2] as i64, r[3] as i64, s.another(0).unwrap() as i64],
        v[pos..pos + 3]
    );
    let mut pair = [0; 2];
    assert_eq!(s.edges(0, &mut pair).unwrap(), v[pos + 3] != 0);
    assert_eq!(pair.map(|x| x as i64), v[pos + 4..pos + 6]);
    pos += 6;
    let mut dst = [0; 6];
    for i in 0..u64::try_from(count).unwrap() {
        assert!(s.read(0, i, &mut dst).unwrap());
        assert_eq!(dst.map(|x| x as i64), v[pos..pos + 6]);
        assert!(s.area(0, i, v[0].try_into().unwrap(), &mut pair).unwrap());
        assert_eq!(pair.map(|x| x as i64), v[pos + 6..pos + 8]);
        pos += 8;
    }
    for i in -1..=v[0] + 1 {
        for start in [false, true] {
            assert_eq!(s.edge(0, i, start, true).unwrap(), v[pos]);
            pos += 1;
        }
    }
    assert_eq!(
        s.finish(1, gap, v[2] != 0, basis, lower, upper, align)
            .unwrap(),
        v[pos]
    );
    pos += 1;
    for i in 0..u64::try_from(count).unwrap() {
        assert!(s.read(1, i, &mut dst[..3]).unwrap());
        assert_eq!(dst.map(|x| x as i64)[..3], v[pos..pos + 3]);
        pos += 3;
    }
    assert_eq!(pos, v.len());
}

fn owner_vectors() {
    let traces = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    assert_eq!(traces.lines().count(), 64);
    for line in traces.lines() {
        let mut fields = line.split('\t');
        let _id = fields.next().unwrap();
        let steps = fields.next().unwrap().parse().unwrap();
        let raw = fields.next().unwrap();
        let values: Vec<i64> = raw[1..raw.len() - 1]
            .split(", ")
            .map(|x| x.parse().unwrap())
            .collect();
        drive(steps, &values);
    }
}

include!("sizing.rs");
fn main() {
    owner_vectors();
}
