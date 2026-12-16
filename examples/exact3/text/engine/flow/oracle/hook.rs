// Each test process arms exactly one return. This hook is reached only after
// the compiler binding has validated the native status.
type Choose = extern "C" fn(i32,u64,u64)->u64;
static SLOT: std::sync::OnceLock<(i32,u64,Choose)> = std::sync::OnceLock::new();
pub fn arm(slot:i32,rust:u64,choose:Choose) {
    assert!(SLOT.set((slot,rust,choose)).is_ok());
}

fn substitute(id:i32,word:u64,mask:u64) -> u64 {
    static DONE: std::sync::atomic::AtomicBool=std::sync::atomic::AtomicBool::new(false);
    if let Some(&(slot,rust,choose))=SLOT.get() {
        if slot==id && !DONE.swap(true,std::sync::atomic::Ordering::Relaxed) {
            eprintln!("reached {id} {word} {rust}");
            assert_eq!(word,rust,"reference at {id}");
            let result=choose(id,word^mask,rust);
            eprintln!("chosen {id} {result}");
            return result;
        }
    }
    word
}
