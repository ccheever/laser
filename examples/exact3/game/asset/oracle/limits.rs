// Mutate every structural byte and combine competing faults. Each expected
// status comes from the unmodified reader, including which refusal wins.
fn refusal_grid(kind: u8, base: Vec<u8>, prefix: usize) {
    use exact_game_asset::{animation::AnimatedModel, model::ModelRecord};
    assert!(base.len() <= 4096);
    let mut mutations = vec![];
    for i in 0..prefix.min(base.len()) {
        for value in [0, 1, 2, 255] {
            if base[i] != value {
                mutations.push((i, value, i, value));
            }
        }
        if i > 5 {
            mutations.push((4, 255, i, 255));
        }
        if i > 9 {
            mutations.push((8, 0, i, 255));
        }
    }
    for page in mutations.chunks(64) {
        let mut packet = vec![kind, page.len() as u8];
        for &(i, x, j, y) in page {
            let mut bytes = base.clone();
            bytes[i] = x;
            bytes[j] = y;
            let b = &bytes[..];
            let status = match kind {
                1 => code(record::picture(b)),
                2 => code(record::sound(b)),
                3 => code(Catalogue::read(b)),
                4 => code(ModelRecord::read(b)),
                5 => code(AnimatedModel::read(b)),
                _ => unreachable!(),
            };
            packet.extend((i as u32).to_le_bytes());
            packet.push(x);
            packet.extend((j as u32).to_le_bytes());
            packet.extend([y, status]);
        }
        packet.extend_from_slice(&base);
        send("refusals", &packet);
    }
}
fn limits() {
    refusal_grid(1, hostile::grid(), 28);
    refusal_grid(1, hostile::named(), 100);
    refusal_grid(1, hostile::paletted(), 80);
    refusal_grid(2, hostile::stereo(), 16);
    refusal_grid(3, hostile::catalogue(), 512);
    refusal_grid(4, models::triangle(), 512);
    refusal_grid(5, models::animated_triangle(), 4096);
    for stride in [0u32, 1, 2, 4, 6, 13, 24, 32, 64, u32::MAX] {
        for base in [0u32, 16, 28, u32::MAX] {
            let max = u64::from((u32::MAX - base) / stride.max(1));
            for n in [
                0u64,
                1,
                max.saturating_sub(1),
                max,
                max + 1,
                u32::MAX as u64 + 1,
                u64::MAX,
            ] {
                let mut row = n.to_le_bytes().to_vec();
                row.extend(stride.to_le_bytes());
                row.extend(base.to_le_bytes());
                let size = n
                    .checked_mul(stride as u64)
                    .and_then(|n| n.checked_add(base as u64))
                    .and_then(|n| u32::try_from(n).ok());
                row.push(if stride == 0 {
                    4
                } else if size.is_none() {
                    6
                } else {
                    0
                });
                row.extend(size.unwrap_or_default().to_le_bytes());
                send("limit", &row);
            }
        }
    }
}
