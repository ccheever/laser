"""Install generated FFI and the narrow overlay in an isolated Cargo workspace."""
from pathlib import Path
import hashlib
import shutil


def install(tree, dest):
    session=tree/"session"
    bindings=session/"ses_bindings"
    bindings.mkdir()
    # Different scratch workspaces share a Cargo target and have the
    # same relative path. Key the package as well as the link name by
    # its actual inputs, so Cargo cannot reuse a stale build executable.
    archive=dest/"libsession.a"
    generated=dest/"session.rs"
    digest=hashlib.sha256(archive.read_bytes())
    digest.update(generated.read_bytes())
    name="ses_bindings_"+digest.hexdigest()[:32]
    (bindings/"Cargo.toml").write_text(f"""[package]
name = "{name}"
version = "0.1.0"
edition = "2021"
[lib]
name = "ses_bindings"
path = "lib.rs"
""")
    shutil.copyfile(generated,bindings/"lib.rs")
    shutil.copyfile(archive,bindings/("lib"+name+".a"))
    (bindings/"build.rs").write_text("""fn main() {
    println!("cargo:rustc-link-search=native={}",std::env::var("CARGO_MANIFEST_DIR").unwrap());
    println!("cargo:rustc-link-lib=static=ARCHIVE");
    println!("cargo:rerun-if-changed=libARCHIVE.a");
}
""".replace("ARCHIVE",name))
    manifest=session/"Cargo.toml"
    dependency='ses_bindings = {path = "ses_bindings", package = "'+name+'"}'
    manifest.write_text(manifest.read_text().replace("[dependencies]\n",
        "[dependencies]\n"+dependency+"\n",1))
    lock=tree/"Cargo.lock"
    body=lock.read_text()
    i=body.index("dependencies = [",body.index('name = "exact-session"'))+len('dependencies = [')
    lock.write_text(body[:i]+f'\n "{name}",'+body[i:]+
        f'\n[[package]]\nname = "{name}"\nversion = "0.1.0"\n')
    for name, source in overlays(tree).items():
        (session/"src"/name).write_text(source)
    connect(session/"src")


def connect(src):
    """Forward resident and driver calls in the isolated workspace only."""
    changes={
        "lib.rs":[
            (".deliver(&work.url, Some(&work.method), |reply|",
             ".deliver_ticket(ticket, &work.url, Some(&work.method), |ticket, reply|"),
            ("table.deliver(&asked.source, None, |reply|",
             "table.deliver_ticket(asked.ticket, &asked.source, None, |ticket, reply|"),
            ("state.test_delivery(asked.ticket, reply)", "state.test_delivery(ticket, reply)"),
            ("table.carrier_asks += usize::from(carried.is_some());",
             "table.observe_carrier(carried.is_some());")],
        "test_driver.rs":[
            ("failures.append(&mut table.errors);", "failures.extend(table.take_messages());"),
            ("carrier_asks: table.carrier_asks,", "carrier_asks: table.carrier_asks(),"),
            ("std::mem::take(&mut table.hits)", "table.hits.take()"),
            ("&table.hits[*observed_hits..]", "table.hits.from(*observed_hits)")],
    }
    for filename,edits in changes.items():
        path=src/filename
        source=path.read_text()
        for old,new in edits:
            assert source.count(old)==1,old
            source=source.replace(old,new)
        path.write_text(source)


def overlays(tree):
    session=tree/"session"
    path=session/"src/test_faults.rs"
    s=path.read_text().replace("use std::collections::HashMap;","")
    faults=(s[:s.index("impl Failure")] +
        s[s.index("#[derive(Debug, Clone)]"):s.index("enum Injection")] +
        s[s.index("#[derive(Clone, Default)]"):s.index("#[derive(Default)]\npub(crate) struct Table")] +
        s[s.index("impl Faults {"):s.index("impl Table {")] +
        Path("oracle/adapter/outputs.rs").read_text() + "\n" +
        Path("oracle/adapter/faults.rs").read_text() + "\n" +
        s[s.index('#[cfg(test)]\n#[path = "test_faults_tests.rs"]'):])
    path=session/"src/request_json.rs"
    s=path.read_text().replace("#[derive(Debug, PartialEq)]","#[derive(Debug)]")
    s=s[:s.index("impl fmt::Display")]+s[s.index("#[derive(Debug)]\npub enum Body"):]
    packet=Path("oracle/pack.rs").read_text().replace("use exact_session::request_json::Body;","use super::Body;")
    packet=packet.replace('_ => unreachable!("scalar is null, boolean or string"),',
                          'Body::Scalar(v) => external(v, data),')
    packet+=Path("oracle/adapter/scalars.rs").read_text()
    requests=(s[:s.index("impl Body {")]+"\nmod packet {\n"+packet+"\n}\n"+
        Path("oracle/adapter/body.rs").read_text())
    return {"test_faults.rs":faults, "request_json.rs":requests}
