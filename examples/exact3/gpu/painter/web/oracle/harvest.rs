fn main(){
    let mut seed=2323u32;
    for (i,rows) in [1,64,495,496,497,504,505,512,1024,2048].into_iter().chain((0..3).map(|_|{
        seed=seed.wrapping_mul(1664525).wrapping_add(1013904223);
        1+seed%1100
    })).enumerate(){
        let d=steps::law(rows);
        let count=exact_gpu_painter_web::painter_steps(rows);
        println!("pub fn test_rows_{i}() -> bool:");
        println!("\tlet d=gpw_drive({rows})");
        println!("\tif d.turns!={} or d.pending!={} or d.submissions!={}: return false",d.turns,d.pending,d.submissions);
        println!("\tif d.trim_turns!={} or d.trim_submissions!={}: return false",d.trim_turns,d.trim_submissions);
        println!("\treturn painter_steps({rows})=={count} and gpw_setup()==1");
    }
    println!("pub fn test_empty() -> bool:\n\treturn painter_steps(0)==0 and painter_steps(4294967295)==0");
    for t in 4..=8 {
        for p in 0..=1 {
            println!("pub fn test_law_{t}_{p}() -> bool:");
            println!("\tlet d=GpwDriven(turns: {t}, submissions: 4, pending: {p}, trim_turns: 2, trim_submissions: 1)");
            println!("\treturn gpw_law(d)=={}",(5..=7).contains(&t) && p>0);
        }
    }
}
