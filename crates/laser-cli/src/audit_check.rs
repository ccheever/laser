//! @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — capture actual Lean reports, never infer axiom or admission results.
use crate::audit::{self, Image, array, json, read, require, string};
use laser_core::{Json, sha256::sha256_hex};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

// Package replay already guards each leanchecker. Guard elaboration/build too;
// only terminate PIDs descended from the process this invocation launched.
const GUARD: &str = r#"
import ctypes, os, subprocess, sys, tempfile, time
lib = ctypes.CDLL('/usr/lib/libproc.dylib')
lib.proc_pidinfo.argtypes = [ctypes.c_int, ctypes.c_int, ctypes.c_uint64, ctypes.c_void_p, ctypes.c_int]
lib.proc_listchildpids.argtypes = [ctypes.c_int, ctypes.c_void_p, ctypes.c_int]
def descendants(pid):
    buf = (ctypes.c_int * 4096)()
    count = lib.proc_listchildpids(pid, buf, ctypes.sizeof(buf))
    result = [pid]
    for child in buf[:max(count, 0)]:
        if child > 0:
            result.extend(descendants(child))
    return result
started = time.monotonic()
timeout = int(sys.argv[1])
with tempfile.TemporaryFile() as log:
    child = subprocess.Popen(sys.argv[2:], stdout=log, stderr=log)
    failure = None
    peak = 0
    while child.poll() is None:
        pids = descendants(child.pid)
        for pid in pids:
            info = ctypes.create_string_buffer(96)
            if lib.proc_pidinfo(pid, 4, 0, info, 96):
                peak = max(peak, int.from_bytes(info.raw[8:16], sys.byteorder))
        if peak > 38_000_000_000:
            failure = 'audit process exceeded 38 GB guard (40 GB lane limit)'
        if time.monotonic() - started > timeout:
            failure = 'audit command exceeded %d seconds' % timeout
        if failure:
            for pid in reversed(pids):
                try: os.kill(pid, 15)
                except ProcessLookupError: pass
            try: child.wait(timeout=5)
            except subprocess.TimeoutExpired:
                for pid in reversed(pids):
                    try: os.kill(pid, 9)
                    except ProcessLookupError: pass
                child.wait()
            break
        time.sleep(0.1)
    log.seek(0)
    sys.stdout.buffer.write(log.read())
if failure:
    print(failure, file=sys.stderr)
print('audit guard: seconds=%.3f peak_rss_bytes=%d' % (time.monotonic()-started, peak), file=sys.stderr)
sys.exit(1 if failure else child.returncode)
"#;

pub(super) fn lean_package(
    root: &Path,
    package: &str,
    label: &str,
    args: &[&str],
) -> Result<String, String> {
    require(
        cfg!(target_os = "macos"),
        "fresh replay currently uses the packages' macOS memory guard; default receipt audit is portable",
    )?;
    let timeout = if args.get(1) == Some(&"build") {
        "3600"
    } else {
        "900"
    };
    eprintln!(
        "laser audit: {}: lake {} (one command at a time, 38 GB / {timeout} s guard)",
        package,
        args.join(" ")
    );
    let toolchain = String::from_utf8(read(root, &format!("{package}/lean-toolchain"))?)
        .map_err(|e| e.to_string())?;
    let result = Command::new("python3")
        .args(["-I", "-c", GUARD, timeout, "lake"])
        .args(args)
        .current_dir(root.join(package))
        .env("ELAN_TOOLCHAIN", toolchain.trim())
        .env("LEAN_NUM_THREADS", "1")
        .env("LAKE_JOBS", "1")
        .output()
        .map_err(|e| format!("fresh Lean audit: {e}"))?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let stage = match args {
        ["--no-cache", "build", _] => "build",
        ["--no-cache", "exe", _] => "replay",
        ["env", "lean", "-M", "30000", path] if path.ends_with("Axioms.lean") => "admissions",
        _ => "statement",
    };
    let log_directory = root.join("showcase/lexer/arm-d/raw/s5audit");
    fs::create_dir_all(&log_directory).map_err(|e| e.to_string())?;
    fs::write(log_directory.join(format!("{label}-{stage}.log")), &text)
        .map_err(|e| e.to_string())?;
    if result.status.success() {
        Ok(text)
    } else {
        Err(format!(
            "fresh Lean audit failed (lake {}):\n{text}",
            args.join(" ")
        ))
    }
}

fn lean(root: &Path, image: &Image, args: &[&str]) -> Result<String, String> {
    lean_package(root, image.package, image.name, args)
}

pub(super) fn source_self_test(root: &Path) -> Result<String, String> {
    let toolchain =
        String::from_utf8(read(root, "validator-s6/lean-toolchain")?).map_err(|e| e.to_string())?;
    let result = Command::new("python3")
        .args([
            "-I",
            "-c",
            GUARD,
            "3600",
            "python3",
            "-I",
            "validator-s6/check_source.py",
            "--self-test",
        ])
        .current_dir(root)
        .env("ELAN_TOOLCHAIN", toolchain.trim())
        .env("LEAN_NUM_THREADS", "1")
        .env("LAKE_JOBS", "1")
        .output()
        .map_err(|e| format!("S6 source self-test: {e}"))?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let directory = root.join("showcase/lexer/arm-d/raw/s5audit");
    fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
    fs::write(directory.join("s6-source-self-test.log"), &text).map_err(|e| e.to_string())?;
    require(
        result.status.success(),
        &format!("S6 source self-test failed:\n{text}"),
    )?;
    Ok(text)
}

pub(super) struct Temporary(pub(super) PathBuf);
impl Temporary {
    pub(super) fn create(text: &str) -> Result<Self, String> {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("laser-audit-{}-{nonce}.lean", std::process::id()));
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|e| e.to_string())?;
        file.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
        Ok(Self(path))
    }
}
impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

pub(super) fn between<'a>(text: &'a str, start: &str, end: &str) -> Result<&'a str, String> {
    text.split_once(start)
        .and_then(|(_, text)| text.split_once(end))
        .map(|(text, _)| text.trim())
        .ok_or_else(|| format!("missing Lean output markers {start} / {end}"))
}
pub(super) fn count(text: &str, prefix: &str) -> Result<i64, String> {
    let values = text
        .lines()
        .filter_map(|line| line.split_once(prefix).map(|(_, tail)| tail))
        .map(|tail| {
            tail.split_whitespace()
                .next()
                .unwrap_or("")
                .parse::<i64>()
                .map_err(|e| e.to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    require(
        values.len() == 1,
        &format!("expected exactly one {prefix} result"),
    )?;
    Ok(values[0])
}
pub(super) fn axioms(text: &str, name: &str) -> Result<Json, String> {
    let prefix = format!("'{name}' depends on axioms: [");
    if text.contains(&format!("'{name}' does not depend on any axioms")) {
        let mut result = Json::object();
        result.set("name", name);
        result.set("axioms", Json::Array(vec![]));
        return Ok(result);
    }
    let start = text
        .split_once(&prefix)
        .ok_or_else(|| format!("missing #print axioms for {name}: {text}"))?
        .1;
    let list = start.split_once(']').ok_or("unterminated axiom report")?.0;
    let mut names = list
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>();
    // Lean may choose a different traversal order; compare sets, publish the standard order.
    names.sort_unstable();
    require(
        names.windows(2).all(|w| w[0] != w[1]),
        "duplicate Lean axiom",
    )?;
    require(
        names
            .iter()
            .all(|n| ["propext", "Classical.choice", "Quot.sound"].contains(n)),
        "nonstandard axiom in Lean report",
    )?;
    let mut result = Json::object();
    result.set("name", name);
    result.set(
        "axioms",
        Json::Array(
            ["propext", "Classical.choice", "Quot.sound"]
                .into_iter()
                .filter(|n| names.contains(n))
                .map(Json::from)
                .collect(),
        ),
    );
    Ok(result)
}

pub(crate) fn fresh(root: &Path, image: &Image, refresh: bool) -> Result<(), String> {
    let directory = image.directory();
    let receipt_path = format!("{directory}/audit-receipt.json");
    let literal_path = format!("{directory}/literal-receipt.json");
    let before = read(root, &literal_path)?;
    audit::check_toolchains(root, image, &json(root, &literal_path)?)?;
    // Receipts embed absolute source locations. A copied trace can otherwise
    // keep a SourceAudit object from another worktree alive indefinitely.
    let trace = root.join(image.source_audit_trace());
    match fs::remove_file(&trace) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("{}: {e}", trace.display())),
    }
    // Do not use --fresh on the huge import closure; package receipt executables
    // replay their selected modules serially and state the imported-object limit.
    lean(root, image, &["--no-cache", "build", image.audit])?;
    let audit_source = format!("{}.lean", image.audit.replace('.', "/"));
    let audit_log = lean(root, image, &["env", "lean", "-M", "30000", &audit_source])?;
    let replay_log = lean(root, image, &["--no-cache", "exe", &image.receipt_exe()])?;
    require(
        replay_log.contains("Kernel replay passed for"),
        "receipt did not report bounded kernel replay",
    )?;
    audit::literal_check(root, image)?;
    let literal = read(root, &literal_path)?;
    if !refresh {
        require(
            before == literal,
            "literal receipt changed during --check; review it and run --refresh to record new audit results",
        )?;
    }
    let mut script = format!(
        "import {}\nimport Validator.Lower.FragmentV1.Refinement\nset_option pp.fullNames true\nset_option format.width 1000\n#eval IO.println \"LASER_STATEMENT_BEGIN\"\n#check @{}\n#eval IO.println \"LASER_STATEMENT_END\"\n",
        image.audit, image.headline
    );
    if image.name == "layout" {
        script = script.replace(
            "set_option pp.fullNames true",
            "set_option pp.fullNames true\nset_option pp.structureInstances false",
        );
    }
    for name in [image.headline, image.literal]
        .into_iter()
        .chain(image.supporting())
    {
        script.push_str(&format!("#print axioms {name}\n"));
    }
    let script = Temporary::create(&script)?;
    let output = lean(
        root,
        image,
        &[
            "env",
            "lean",
            "-M",
            "30000",
            script.0.to_str().ok_or("temporary path is not UTF-8")?,
        ],
    )?;
    let mut receipt = Json::object();
    receipt.set("format", "laser-audit-receipt-v1");
    receipt.set("evidenceSha256", audit::evidence_hashes(root)?);
    receipt.set("image", image.name);
    receipt.set("literalReceiptSha256", sha256_hex(&literal));
    receipt.set("headline", image.headline);
    receipt.set("literalTheorem", image.literal);
    receipt.set(
        "statement",
        between(&output, "LASER_STATEMENT_BEGIN", "LASER_STATEMENT_END")?,
    );
    receipt.set(
        "axiomReports",
        Json::Array(
            [image.headline, image.literal]
                .into_iter()
                .chain(image.supporting())
                .map(|name| axioms(&output, name))
                .collect::<Result<_, _>>()?,
        ),
    );
    receipt.set("admissions", count(&audit_log, "Exact admission audit: ")?);
    receipt.set(
        "reachableDeclarations",
        count(&audit_log, "Implementation audit: ")?,
    );
    receipt.set(
        "ownedDeclarations",
        count(&audit_log, "Owned module audit: ")?,
    );
    receipt.set("leanSources", count(&audit_log, "Kernel-source audit: ")?);
    receipt.set("replay", "passed (bounded; imported objects trusted)");
    // Confirm the measured values before publishing or comparing any receipt.
    require(
        receipt.get("admissions").and_then(Json::as_i64) == Some(0),
        "fresh audit contains admissions",
    )?;
    require(
        array(&array(&receipt, "axiomReports")?[0], "axioms")?.len() == 3,
        "headline must use exactly the standard three axioms",
    )?;
    audit::validate_receipt(root, image, &receipt, &literal)?;
    if refresh {
        receipt.set(
            "capturedUtc",
            audit::process(root, "date", &["-u", "+%Y-%m-%dT%H:%M:%SZ"])?,
        );
        fs::write(
            root.join(&receipt_path),
            format!("{}\n", receipt.to_string_compact()),
        )
        .map_err(|e| format!("{receipt_path}: {e}"))?;
        eprintln!("laser audit: recorded {receipt_path}");
    } else {
        let old = json(root, &receipt_path)?;
        receipt.set("capturedUtc", string(&old, "capturedUtc")?);
        require(
            old == receipt,
            "fresh results differ from audit receipt; review changes, then use --refresh",
        )?;
    }
    audit::s6::fresh(root, refresh)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_missing_counts_and_admissions() {
        assert!(count("", "Exact admission audit: ").is_err());
        assert!(
            count(
                "Exact admission audit: 0 declarations\nExact admission audit: 0 declarations",
                "Exact admission audit: "
            )
            .is_err()
        );
        assert!(axioms("'T' depends on axioms: [propext, sorryAx]", "T").is_err());
        assert!(axioms("'T' depends on axioms: [propext, propext]", "T").is_err());
    }
}
