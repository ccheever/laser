mod k {
    include!(concat!(env!("AH_ABI"), "/cases.rs"));
}

struct Transfer {
    state: [u32; 5],
    op: u32,
}
impl Transfer {
    fn step(&mut self, expected: u32, reply: i32) {
        assert_eq!(self.op, expected);
        self.op = k::ah_transfer_complete(&mut self.state, expected, reply).unwrap();
    }
}

fn main() {
    let (mut seed, mut missing, mut refused, mut failures, mut published) =
        (0x1337cf19u32, 0, 0, 0, 0);
    for i in 0..1_000_000 {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let kind = i % 7;
        let present = seed % 5 != 0;
        let length = ((seed >> 9) % 8) as i32 - 1;
        let n = if seed % 11 == 0 && kind >= 4 {
            0x80000000u64
        } else {
            u64::from((seed >> 19) % 6)
        };
        let failed = |step| i32::from((seed >> 24) % 23 == step);
        let mut state = [0; 5];
        let op = k::ah_transfer_start(&mut state, kind, present, n).unwrap();
        let mut req = Transfer { state, op };
        let want = if kind < 4 {
            if !present {
                missing += 1;
                [0, 1, 1, 4][kind as usize]
            } else {
                req.step(6, length);
                if kind == 2 {
                    if length <= 0 {
                        1
                    } else {
                        req.step(9, 1 - failed(9));
                        if failed(9) == 1 {
                            0
                        } else {
                            req.step(10, 0);
                            2
                        }
                    }
                } else if kind != 3 && length < 0 {
                    0
                } else {
                    req.step(7, failed(7));
                    if failed(7) == 1 {
                        0
                    } else if kind == 3 && length as u64 != n {
                        5
                    } else if kind != 3 && length == 0 {
                        1
                    } else {
                        req.step(if kind == 3 { 11 } else { 8 }, 0);
                        req.step(12, failed(12));
                        if failed(12) == 1 {
                            0
                        } else {
                            2
                        }
                    }
                }
            }
        } else if n > i32::MAX as u64 {
            3
        } else if kind == 4 {
            req.step(13, 1 - failed(13));
            if failed(13) == 1 {
                0
            } else {
                2
            }
        } else if kind == 5 {
            req.step(14, 1 - failed(14));
            if failed(14) == 1 {
                0
            } else {
                if n > 0 {
                    req.step(15, 0);
                }
                2
            }
        } else {
            req.step(16, 1 - failed(16));
            if failed(16) == 1 {
                0
            } else {
                req.step(17, 1 - failed(17));
                if failed(17) == 1 {
                    0
                } else {
                    let mut done = 2;
                    for index in 0..n as u32 {
                        assert_eq!(req.state[4], index);
                        req.step(18, 1 - failed(18));
                        if failed(18) == 0 {
                            req.step(19, failed(19));
                        }
                        if failed(18) + failed(19) > 0 {
                            req.step(22, 0);
                            done = 0;
                            break;
                        }
                        req.step(20, 0);
                        req.step(21, failed(21));
                        if failed(21) == 1 {
                            req.step(23, 0);
                            done = 0;
                            break;
                        }
                    }
                    done
                }
            }
        };
        assert_eq!(req.op, want);
        assert_eq!(req.state[1], want);
        match want {
            0 => failures += 1,
            1 | 2 => published += 1,
            _ => refused += 1,
        }
    }
    println!("1000000 {missing} {refused} {failures} {published}");
}
