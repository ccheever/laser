use exact_cli::spec::{ArgKind, Cancellation, Progress, SideEffect};

fn main() {
    // table.rs traverses OPERATIONS for every verb. Exercise the enum
    // domains in full, including cases absent from the pinned table.
    let mut words = String::new();
    for arg in [ArgKind::String, ArgKind::Path, ArgKind::Integer] {
        words.push_str(&format!("0\t{}\t{}\n", arg as u32, arg.word()));
    }
    for effect in [SideEffect::WritesFiles, SideEffect::Network, SideEffect::Spawns, SideEffect::Device] {
        words.push_str(&format!("1\t{}\t{}\n", effect as u32, effect.word()));
    }
    for progress in [Progress::None, Progress::Events] {
        words.push_str(&format!("2\t{}\t{}\n", progress as u32, progress.word()));
    }
    for cancel in [Cancellation::Instant, Cancellation::PerFile] {
        words.push_str(&format!("3\t{}\t{}\n", cancel as u32, cancel.word()));
    }
    std::fs::write("words.tsv", words).unwrap();
}
