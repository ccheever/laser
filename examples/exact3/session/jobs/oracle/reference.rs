mod gen_records;
mod generated;
#[path = "jobs_ffi.rs"]
mod k;

fn main() {
    if std::env::args().nth(1).is_some() {
        let roles = gen_records::roles();
        generated::compare(&roles);
        let (style, token, refused) = gen_records::compare(1_000_000);
        let (found, missing) = gen_records::manifests(1_000_000);
        println!(
            "{style} {token} {refused} {found} {missing} {}",
            roles.len()
        );
    } else {
        exact_session::jobs_vectors(&std::env::temp_dir());
    }
}
