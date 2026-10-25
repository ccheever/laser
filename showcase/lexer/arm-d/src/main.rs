// @ref LLP 0002.003#36-benchmark-discipline — common timing and project, after full loaded equality
fn main() {
    match lexer_arm_d::adapter::prepare() {
        Ok(report) => eprintln!("{report}"),
        Err(e) => {
            eprintln!("arm-d image check failed: {e}");
            std::process::exit(1);
        }
    }
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["--image-info"] {
        let (manifest, literal) = lexer_arm_d::adapter::exports().expect("prepared exports");
        println!(
            "{{\"standin\":{},\"image_sha256\":\"{}\",\"bytes\":{},\"entry_offset\":{}}}",
            lexer_arm_d::linked::IS_STANDIN,
            lexer_arm_d::digest::sha256(&literal),
            literal.len(),
            manifest.entry_offset
        );
        return;
    }
    if args.first().is_some_and(|s| s == "--goldens") && args.len() == 2 {
        if lexer_arm_d::linked::IS_STANDIN {
            eprintln!("stand-in is not the lexer; golden correctness is unavailable");
            std::process::exit(1);
        }
        match lexer_common::check_goldens(lexer_arm_d::adapter::lex, &args[1]) {
            Ok(n) => {
                println!("{n} projected goldens passed");
                return;
            }
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
    }
    lexer_common::harness_main(
        if lexer_arm_d::linked::IS_STANDIN {
            "arm-d-STANDIN-NOT-LEXER"
        } else {
            "arm-d"
        },
        lexer_arm_d::adapter::lex,
    )
}
