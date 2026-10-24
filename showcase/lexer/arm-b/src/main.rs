fn main() {
    let entry: lexer_common::LexFn = if lexer_arm_b::SCAN_ABLATION || cfg!(feature = "block-masks")
    {
        let path = std::env::args_os()
            .nth(2)
            .expect("expected mode and input path");
        lexer_arm_b::prepare_input(&std::fs::read(path).expect("ablation input"));
        lexer_arm_b::profile_lex
    } else {
        lexer_arm_b::lex
    };
    lexer_common::harness_main("b", entry)
}
