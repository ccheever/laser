// Keep the path and frame boundaries but cut repeated work to the first
// iteration and its first reuse. Never substitute these for the full ABI runs.
use super::{decode, encode, push, u, validate_trace, Command::*};
use std::fs;

fn reduced(src: &[u8], id: usize) -> Vec<u8> {
    assert_eq!(u(src, 24), 0);
    let mut b = src[..32].to_vec();
    let mut p = 32;
    for _ in 0..=u(src, 28) {
        let q = p + 4 + u(src, p) as usize;
        let mut f = decode(&src[p + 4..q]).unwrap();
        p = q;
        let cmds = &mut f.commands;
        match id {
            37209 => {
                if cmds.len() == 4003 {
                    assert!(cmds[2..4002]
                        .chunks_exact(2)
                        .all(|pair| pair == &cmds[2..4]));
                    cmds.drain(6..4002);
                }
            }
            57154..=57159 => {
                for cmd in cmds.iter_mut() {
                    match cmd {
                        CreateBindGroupLayout(_, v) if v.len() == 4000 => v.truncate(2),
                        CreateBindGroup(_, _, v) if v.len() == 4000 => {
                            if v[0].binding == 4000 {
                                v.truncate(2)
                            } else {
                                v.drain(..3998);
                            }
                        }
                        BeginRenderPass(d) if d.reads.len() == 4000 => {
                            d.reads.drain(..3998);
                        }
                        _ => (),
                    }
                }
                if let Some(i) = cmds.iter().position(|c| matches!(c, Draw(..))) {
                    if cmds.len() > 4000 {
                        assert!(cmds[i..i + 4000].iter().all(|c| c == &cmds[i]));
                        cmds.drain(i + 2..i + 4000);
                    }
                }
            }
            57187..=57190 | 57202..=57206 => match cmds.len() {
                6400 => {
                    assert!(cmds.iter().all(|c| matches!(c, CreateBuffer(..))));
                    cmds.truncate(2)
                }
                6399 => {
                    assert!(cmds.iter().all(|c| matches!(c, Destroy(..))));
                    cmds.truncate(1)
                }
                _ => (),
            },
            _ => panic!("unclassified large trace {id}"),
        }
        let bytes = encode(&f);
        push(&mut b, bytes.len() as u32);
        b.extend(bytes);
    }
    assert_eq!(p, src.len());
    assert!(b.len() < src.len());
    b
}

pub fn write(id: usize, src: &[u8], answer: &[u8]) {
    let dir = std::path::Path::new(env!("S")).join("reduced");
    fs::create_dir_all(&dir).unwrap();
    let b = reduced(src, id);
    let a = validate_trace(&b, false);
    // Compare the final decision and the complete refusal message. The
    // command index and visit counts are recomputed by the stock validator.
    let j = u(src, 28) as usize * 20;
    assert_eq!(u(&a, j) == u32::MAX, u(answer, j) == u32::MAX);
    if u(&a, j) != u32::MAX {
        assert_eq!(a[j + 4..], answer[j + 4..]);
    }
    let mut packet = [3, b.len() as u32, a.len() as u32]
        .map(u32::to_le_bytes)
        .concat();
    packet.extend(b);
    packet.extend(a);
    fs::write(dir.join(id.to_string()), packet).unwrap();
}
