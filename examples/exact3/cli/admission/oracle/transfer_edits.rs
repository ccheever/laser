#![allow(dead_code)]
mod k {
    include!(env!("XCLI_BINDINGS"));
}
include!("parse.rs");
include!("edit_types.rs");
use std::path::Path;

fn main() {
    let cwd = Path::new("/work");
    let mut seed = 1381629u64;
    let mut next = || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (seed >> 32) as u32
    };
    for i in 0..1_000_000u32 {
        let n = next();
        let applicability = match n % 3 {
            0 => contract::FixApplicability::MachineApplicable,
            1 => contract::FixApplicability::PossiblyWrong,
            _ => contract::FixApplicability::None,
        };
        let mut files = Vec::new();
        for f in 0..next() % 4 {
            let mut replacements = Vec::new();
            for j in 0..next() % 4 {
                let start = (n as usize) + j as usize * 8;
                replacements.push(contract::TextReplacement {
                    start,
                    end: start + (next() % 6) as usize,
                    text: format!("é\n\0🌐{n}:{f}:{j}"),
                });
            }
            files.push(contract::FileReplacement {
                file: format!("/work/{n}/café{f}.contract"),
                revision: format!("sha256:{i:064x}"),
                replacements,
            });
        }
        let fix = contract::DiagnosticFix {
            title: format!("{i}🌐\n"),
            applicability,
            files,
        };
        let expected = stock::to_diag_fix(cwd, &fix);
        let got = client::to_diag_fix(cwd, &fix);
        if expected != got {
            println!("edit mismatch {i}");
            std::process::exit(1);
        }
    }
    println!("1000000");
}
