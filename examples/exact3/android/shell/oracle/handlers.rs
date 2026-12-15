use exact_android_shell::{boundary::Surface, ShellCrossing};
use std::sync::{Arc, Mutex};
pub fn emit() {
    println!("pub fn test_ash_created() -> bool:\n\tfacets fuel");
    for capacity in [false, true] {
        let (main, _frame) = ShellCrossing::<u32>::new().split();
        let errors = Arc::new(Mutex::new(Vec::new()));
        let store = errors.clone();
        let mut surface = Surface::open(
            main,
            || (1, 2),
            Arc::new(move |r| store.lock().unwrap().push(r.unwrap_err())),
            |_| Ok(()),
        )
        .unwrap();
        if capacity {
            for i in 0..5 {
                surface.created(i, Some(i as u32), (10, 20));
            }
        } else {
            surface.created(1, None, (10, 20));
        }
        surface.created(7, None, (20, 30));
        let lines = errors.lock().unwrap();
        assert_eq!(lines.len(), 1);
        let message = &lines[0];
        let name = if capacity { "reopen" } else { "restore" };
        println!("\tlet {name}=b\"{message}\"\n\tfor i in 0..<{name}.len:\n\t\tif ash_reason({capacity},i)!=as_u32({name}[i]): return false\n\tif ash_reason({capacity},{name}.len)!=256: return false");
    }
    println!("\treturn true");
}
