"""Apply adapters only to the disposable workspace. Preserve Rust tests verbatim."""
from pathlib import Path
import os, re, shutil, subprocess
from statistics import median


row_entries = ("apply_patch", "clear", "clear_authored", "cleared_mask", "copy_rows", "changed_mask")


def overlay(dest, trace):
    source = dest/"kernel/style/src"
    build = source.parent/"build.rs"
    # exact-schema hashes the production build and codec files. Leave
    # those inputs untouched. Cargo runs a separate entry in the overlay.
    # copytree preserves source mtimes even when replacing a previous
    # overlay. Force exact-schema to recompute its digest from this tree.
    (dest/"kernel/schema/build.rs").touch()
    crate = source.parent
    manifest = crate/"Cargo.toml"
    manifest.write_text(manifest.read_text().replace('build = "build.rs"', 'build = "k_build.rs"'))
    shutil.copytree(crate/"build",crate/"k_build")
    shutil.copyfile("oracle/adapter/main.rs",crate/"k_build.rs")
    shutil.copyfile("oracle/adapter/raw.rs",crate/"k_build/host.rs")
    shutil.copyfile("oracle/adapter/raw.rs",crate/"examples/raw.inc")
    for name in ("validate.rs","schema_input.rs"):
        shutil.copy(Path("oracle/adapter")/name,crate/"k_build")
    apply_codec(dest, Path("oracle/adapter/codec.rs"))
    for name in ("codec_tag.rs","default_input.rs","defaults.rs"):
        shutil.copy(Path("oracle/adapter")/name,crate/"k_build")
    example = crate/"examples/generator.rs"
    example.write_text(example.read_text().replace('include!("../build/', 'include!("../k_build/').replace('include!("storage_input.inc");',''))
    driver=Path("oracle/adapter/driver_adapter.rs")
    shutil.copyfile(driver,example.parent/"driver.inc")
    apply_errors(source,Path("oracle/adapter"))
    shutil.copyfile("oracle/adapter/transfer_adapter.rs",crate/"k_build/transfer_adapter.inc")
    shutil.copyfile("oracle/adapter/mask_adapter.rs",crate/"k_build/mask_adapter.inc")
    shutil.copyfile("oracle/adapter/diff_adapter.rs",crate/"k_build/diff_adapter.inc")
    shutil.copyfile("oracle/adapter/mask_overlay.rs",crate/"k_build/mask_overlay.rs")
    generated=source/"generated.rs"
    code=generated.read_text()
    assert '"/schema.rs"' in code
    generated.write_text(code.replace('"/schema.rs"','"/forwarded.rs"'))
    lib = source/"lib.rs"
    prefix = lib.read_text().split("// A terminal host")[0]
    lib.write_text(prefix+Path("oracle/adapter/diagnostic.rs").read_text())
    viewport = source/"style/viewport.rs"
    prefix = viewport.read_text().split("impl ViewportUnit {")[0]
    viewport.write_text(prefix+Path("oracle/adapter/viewport.rs").read_text())
    path = source/"style.rs"
    new, count = re.subn(r"(?ms)^pub\(crate\) fn parse_pixel_length.*?^}",
                         Path("oracle/adapter/pixel.rs").read_text().strip(), path.read_text())
    assert count==1
    path.write_text(new)
    for name in ["position_try","ratio"]:
        path = source/(name+".rs")
        tests = path.read_text().split("#[cfg(test)]",1)[1]
        path.write_text((Path("oracle/adapter")/path.name).read_text()+"\n#[cfg(test)]"+tests)


    # Audit which forwards are actually reached by the unchanged suites.
    # Omit the probes from timed builds.
    if trace:
        for name in row_entries:
            adapter = "transfer_adapter.inc" if name=="copy_rows" else "mask_adapter.inc"
            if name=="changed_mask": adapter = "diff_adapter.inc"
            path = crate/"k_build"/adapter
            code = path.read_text()
            start = code.index(f"pub fn {name}(")
            body = code.index("{",start)+1
            path.write_text(code[:body]+'\n        eprintln!("ks-entry-'+name+'!");'+code[body:])
        for name, entry in [("generated","fn bits(text: &str) -> Option<u8> {"),
                            ("position_try","pub fn parse(css: &str) -> Option<Self> {"),
                            ("ratio","pub fn parse(css: &str) -> Option<Self> {"),
                            ("style/viewport","pub(super) fn parse(text: &str) -> Option<Dimension> {"),
                            ("style","pub(crate) fn parse_pixel_length(token: &str) -> Option<f32> {")]:
            f = source/(name+".rs")
            code = f.read_text()
            assert code.count(entry)==1, name
            f.write_text(code.replace(entry,entry+'\n    eprintln!("ks-entry-'+name+'!");'))


def suites(cargo, folder, env, counts, row_counts=None):
    results = {}
    for package in ["exact-kernel-style","exact-svg-file"]:
        options = env
        if env:
            trace = Path(os.environ["CARGO_TARGET_DIR"])/("trace_"+package)
            trace.write_text("")
            options = dict(env,KS_TRACE_PATH=str(trace))
        log = cargo(folder,"test","-p",package,"--","--nocapture",env=options)
        if env:
            row_counts[package] = {key:log.count("ks-entry-"+key+"!") for key in row_entries}
            counts[package] = {key:log.count("ks-entry-"+key+"!") for key in
                               ("position_try","ratio","style/viewport","style","generated")}
            # OnceLock records each new parser binding once per test process.
            calls = trace.read_text().splitlines()
            for key in ("ks_len_route","ks_len_parse","ks_len_plain"):
                counts[package][key] = calls.count(key)
                assert counts[package][key]>0,(package,key,calls)
        rows = re.findall(r"test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; .*? (\d+) filtered out",log)
        assert rows and all(a==b==c=="0" for _,a,b,c in rows),log
        results[package] = sum(int(n) for n,*_ in rows)
        assert results[package]
    return results


def benchmark(work, cargo, env, report):
    bins = {}
    for folder in ["stock","integrated"]:
        examples = work/folder/"kernel/style/examples"
        examples.mkdir(exist_ok=True)
        shutil.copy("oracle/bench.rs",examples)
        cargo(folder,"build","-p","exact-kernel-style","--example","bench",
              env=env if folder=="integrated" else None)
        target = Path(os.environ["CARGO_TARGET_DIR"])/folder
        bins[folder] = target/"release/examples/bench"
    samples = []
    expected = None
    for n in range(9):
        order = ["stock","integrated","control"]
        order = order[n%3:]+order[:n%3]
        if n%2:
            order.reverse()
        sample = {}
        for key in order:
            p = subprocess.run([shutil.which("time"),"-l",bins.get(key,bins["stock"])],
                               text=True, capture_output=True, check=True)
            *answers, totals = p.stdout.splitlines()
            ns, checksum = map(int,totals.split())
            if expected is None:
                expected = answers,checksum
            assert expected==(answers,checksum) and len(answers)==7
            rss = int(re.search(r"(\d+)\s+maximum resident set size",p.stderr)[1])
            sample[key] = dict(ns=ns, peak_rss_bytes=rss)
        samples.append(sample)
        print(sample, flush=True)
    report.update(workload="position-try parse, canonical CSS and drop", calls=140000,
                  warmup=7000, samples=samples, outputs=expected,
                  paired_change_pct=median(100*(r["integrated"]["ns"]/r["stock"]["ns"]-1) for r in samples))



def apply_codec(dest,adapter):
    build = dest/"kernel/style/k_build"
    source = build/"codec.rs"
    text=source.read_text()
    # Keep the Rust declaration of GridSeam for ABI transport.
    source.write_text(text[text.index("enum GridSeam"):text.index("fn emit_grid_seam")]+adapter.read_text()+
                      '\ninclude!("defaults.rs");\n')
    (build/"rare.rs").write_text(Path("oracle/adapter/storage_input.rs").read_text())
    (build/"cold.rs").write_text(Path("oracle/adapter/storage_adapter.rs").read_text())


def apply_errors(source, adapters):
    # Keep the public Rust enum declarations and the Error trait markers.
    # Keep the ABI clone derives. Forward equality, Debug, Display and From to K.
    path=source/"error.rs"
    code=path.read_text()
    assert code.count("#[derive(Debug, Clone,")==3
    code=code.replace("#[derive(Debug, Clone, Copy, PartialEq, Eq)]", "#[derive(Clone, Copy)]")
    code=code.replace("#[derive(Debug, Clone, PartialEq, Eq)]", "#[derive(Clone)]")
    conversion=code.index("impl From<StyleDomainError> for DecodeError")
    style_value=code.index("/// A dynamic style write")
    display=code.index("impl fmt::Display for StyleValueError")
    markers=code.index("impl std::error::Error for StyleValueError")
    path.write_text(code[:conversion]+code[style_value:display]+code[markers:]+
                    (adapters/"error_adapter.rs").read_text())
    shutil.copyfile(adapters/"error_input.rs",source/"error_input.inc")
    generated=source/"generated.rs"
    code=generated.read_text()
    generated.write_text(code[:code.index("    impl SafeArea {")]+
                         (adapters/"safe_area.rs").read_text()+
                         code[code.index("    include!(concat!"):])
