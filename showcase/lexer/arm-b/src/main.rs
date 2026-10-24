fn main() {
    // [inferred] The ABI has no scratch parameter. Reserve this thread's arena
    // before entering the shared harness and hence before warmup or timing.
    let path = std::env::args_os()
        .nth(2)
        .expect("expected mode and input path");
    let n = std::fs::metadata(&path).expect("input metadata").len() as usize;
    if lexer_arm_b::SCAN_ABLATION {
        lexer_arm_b::prepare_input(&std::fs::read(&path).expect("ablation input"));
    } else {
        lexer_arm_b::prepare(n);
    }
    lexer_common::harness_main("b", lexer_arm_b::lex)
}
