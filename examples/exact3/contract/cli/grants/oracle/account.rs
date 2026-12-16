// The test constructs each source tree, including secondary entries and an
// existing plan. Observe it before App::drop releases the temporary files.
use std::fs;
use std::process::Output;

trait Observe {
    fn observe(&mut self) -> std::io::Result<Output>;
}

impl Observe for Command {
    fn observe(&mut self) -> std::io::Result<Output> {
        let args: Vec<_> = self.get_args().map(PathBuf::from).collect();
        let input = args.last().unwrap();
        let root = input.parent().unwrap();
        let plan = &args[args.iter().position(|x| x == Path::new("-o")).unwrap() + 1];
        let normalize = |s: &str| {
            s.replace(plan.to_str().unwrap(), "$PLAN")
                .replace(root.to_str().unwrap(), "$APP")
        };
        let argv: Vec<_> = args
            .iter()
            .map(|x| normalize(x.to_str().unwrap()))
            .collect();
        let before = fs::read(plan).ok();
        let source = fs::read_to_string(input)?;
        let manifest = fs::read_to_string(root.join("app.json")).ok();
        let watch = fs::read_to_string(root.join("watch.contract")).ok();
        let ts = fs::read_to_string(root.join("app.ts")).ok();
        let output = self.output()?;
        let after = fs::read(plan).ok();
        let stdout = normalize(std::str::from_utf8(&output.stdout).unwrap());
        let stderr = normalize(std::str::from_utf8(&output.stderr).unwrap());
        let unavailable = stderr.contains("TypeScript native driver unavailable");
        let row = serde_json::json!({
            "argv": argv, "source": source, "manifest": manifest, "watch": watch, "ts": ts,
            "before": before, "exit": output.status.code(), "stdout": stdout, "stderr": stderr,
            "published": after.is_some(), "unchanged": before == after,
            "map": plan.with_extension("plan.map.json").exists(), "driver_missing": unavailable
        });
        println!("{row}");
        // The original test returns on a missing driver. Probe the other
        // flag as well and label both failures in the transcript.
        if unavailable && !args.contains(&PathBuf::from("--dev")) {
            let extra = Command::new(self.get_program())
                .args(&args[..args.len() - 1])
                .arg("--dev")
                .arg(input)
                .observe()?;
            assert!(!extra.status.success());
        }
        Ok(output)
    }
}
