// @ref LLP 0002.003#112-registered-bars — measure the proved step against arm (b)'s identical job
mod check;
mod inputs;
mod native;
mod timing;

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = "showcase/lexer/bench/raw/dev-accepted.cat".to_owned();
    let mut rounds = 21usize;
    let mut set = "all".to_owned();
    let mut check_only = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--input" => input = args.next().ok_or("missing --input value")?,
            "--rounds" => rounds = args.next().ok_or("missing --rounds value")?.parse()?,
            "--set" => set = args.next().ok_or("missing --set value")?,
            "--check-only" => check_only = true,
            "--help" => {
                println!("lexer_stepbench [--input dev-accepted.cat] [--rounds 21] [--set all|realistic|short|long] [--check-only]");
                return Ok(());
            }
            _ => return Err(format!("unknown option {arg}").into()),
        }
    }
    if rounds == 0 || !["all", "realistic", "short", "long"].contains(&set.as_str()) {
        return Err("positive --rounds and --set all|realistic|short|long required".into());
    }
    native::verify_images();
    let sets = inputs::prepare(std::fs::read(&input)?)?;
    let sites = check::sites(&sets);
    check::s1();
    eprintln!("MILESTONE differential equal {}", timing::utc());
    println!("{{\"kind\":\"validation\",\"timestamp_utc\":{},\"sites\":{},\"s1_cases_per_arm\":30000,\"arms\":3,\"image_words\":[84,159],\"rustc\":{},\"rustflags\":{},\"armb_features\":[\"prefix-1\",\"paired-lines\",\"fused\"]}}", timing::quote(&timing::utc()), sites, timing::quote(env!("STEPBENCH_RUSTC")), timing::quote(env!("STEPBENCH_RUSTFLAGS")));
    if !check_only {
        timing::run(&sets, &set, rounds, &input);
    }
    eprintln!("MILESTONE run end {}", timing::utc());
    Ok(())
}
