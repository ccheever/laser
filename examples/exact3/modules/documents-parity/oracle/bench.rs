const ROUNDS: usize = 200000;
fn once(k_arm: bool) -> u32 {
    let s = std::hint::black_box(
        "content://com.android.externalstorage.documents/document/primary%3Anotes.txt",
    );
    if k_arm {
        k::doc_saf(s.as_bytes()).unwrap()
    } else {
        1 + exact_documents_parity::validate_android_saf_uri(s).unwrap() as u32
    }
}
