use crate::{BakeError, bake::BakedSession};
use exact_plan::NodesId;

pub(crate) fn lint_at(
    runner: &mut BakedSession,
    viewport: (f32, f32),
    answered: bool,
) -> Result<(), BakeError> {
    let mut roots = crate::walk_loan::requests(runner, viewport);
    let mut error: Option<String> = None;
    let input = loop {
        let mut d = [0; 16];
        let n = cli_k::cli_lint_request(&roots, &mut d).unwrap();
        if n == 0 {
            break crate::lint_loan::pack(runner, viewport, answered);
        }
        assert_eq!(n, 16);
        let word = |i: usize| u32::from_le_bytes(d[i..i + 4].try_into().unwrap());
        if word(0) == 1 {
            let mut b = vec![0; 16];
            b[0..4].copy_from_slice(&d[4..8]);
            b[12..16].copy_from_slice(&u32::MAX.to_le_bytes());
            b.extend(error.unwrap().as_bytes());
            break b;
        }
        match runner.compute_layout(word(4), f32::from_bits(word(8)), f32::from_bits(word(12))) {
            Ok(()) => {
                let done = u32::from_le_bytes(roots[4..8].try_into().unwrap()) + 1;
                roots[4..8].copy_from_slice(&done.to_le_bytes());
            }
            Err(message) => {
                error = Some(message);
                roots[8] = 1;
            }
        }
    };
    let mut dst = vec![0; 256];
    loop {
        let n = cli_k::cli_lint_at(&input, &mut dst).expect("K lint trap");
        if n == 0 {
            return Ok(());
        }
        if n == -1 {
            dst.resize(dst.len().checked_mul(2).unwrap(), 0);
            continue;
        }
        let site = u32::from_le_bytes(dst[..4].try_into().unwrap());
        let bytes = &dst[4..usize::try_from(n).expect("invalid lint loan")];
        let (id, message) = std::str::from_utf8(bytes)
            .unwrap()
            .split_once('\0')
            .unwrap();
        let id = match id {
            "bake-zero-size" => "bake-zero-size",
            "bake-scroll-unbounded" => "bake-scroll-unbounded",
            "bake-layout" => "bake-layout",
            _ => panic!("invalid K lint tag"),
        };
        return Err(BakeError::Lint {
            site: (site != u32::MAX).then_some(NodesId(site)),
            id,
            message: message.to_owned(),
        });
    }
}
