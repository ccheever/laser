mod generated;
#[path = "jobs_ffi.rs"]
mod k;

fn main() {
    if std::env::args().nth(1).is_some() {
        generated::compare();
    } else {
        exact_session::jobs_vectors(&std::env::temp_dir());
    }
}
