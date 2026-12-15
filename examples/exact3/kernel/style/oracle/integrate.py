"""Apply adapters only to the disposable workspace. Preserve Rust tests verbatim."""
from pathlib import Path
import os, re, shutil, subprocess
from statistics import median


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
    spec = build.read_text().replace('include!("build/','include!("k_build/')
    (crate/"k_build.rs").write_text(spec.replace('include!("k_build/validate.rs");',
        'include!("k_build/schema_input.rs");\ninclude!("k_build/validate.rs");'))
    for name in ("validate.rs","schema_input.rs"):
        shutil.copy(Path("oracle/adapter")/name,crate/"k_build")
    apply_codec(dest, Path("oracle/adapter/codec.rs"))
    shutil.copy("oracle/adapter/codec_tag.rs",crate/"k_build")
    kbuild = crate/"k_build.rs"
    kbuild.write_text(''.join(line if line!='include!("k_build/codec.rs");\n'
                              else 'include!("k_build/codec_tag.rs");\n'+line
                              for line in kbuild.read_text().splitlines(keepends=True)))
    example = crate/"examples/generator.rs"
    example.write_text(example.read_text().replace('include!("../build/', 'include!("../k_build/'))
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
        for name, entry in [("position_try","pub fn parse(css: &str) -> Option<Self> {"),
                            ("ratio","pub fn parse(css: &str) -> Option<Self> {"),
                            ("style/viewport","pub(super) fn parse(text: &str) -> Option<Dimension> {"),
                            ("style","pub(crate) fn parse_pixel_length(token: &str) -> Option<f32> {")]:
            f = source/(name+".rs")
            code = f.read_text()
            assert code.count(entry)==1, name
            f.write_text(code.replace(entry,entry+'\n    eprintln!("ks-entry-'+name+'!");'))


def suites(cargo, folder, env, counts):
    results = {}
    for package in ["exact-kernel-style","exact-svg-file"]:
        log = cargo(folder,"test","-p",package,"--","--nocapture",env=env)
        if env:
            counts[package] = {key:log.count("ks-entry-"+key+"!") for key in
                               ("position_try","ratio","style/viewport","style")}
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
    # Keep the Rust default formatter until K owns its failure behavior.
    text=(text[:text.index("fn emit_grid_seam")] +
          "impl Codec {\n" + text[text.index("    fn default_expr"):text.index("    fn decode_expr")] +
          "}\n" + text[text.index("fn default_of"):])
    source.write_text(text+"\n"+adapter.read_text())
    for file, names in (("rare",("at","emit_rare_copy")),("cold",("emit_inherited_colors","emit_cold_copy"))):
        path=build/(file+".rs")
        text=path.read_text()
        for name in names:
            text,n=re.subn(r"(?ms)(?:^///[^\n]*\n)*^fn "+name+r"\(.*?^\}\n","",text)
            assert n==1,name
        path.write_text(text)
