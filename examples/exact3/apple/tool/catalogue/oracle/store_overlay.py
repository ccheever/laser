"""Install only in the private Rust tree after example comparisons."""
from pathlib import Path
import json
import os
import shutil
import sys

here=Path(__file__).resolve().parent
root=here.parents[1]
sys.path.insert(0,str(root/"oracle"))
from adapter import overlay


def install(folder, library, joined=False):
    tool=folder/"exact3/apple/tool"
    assert (folder/".controls-workspace").is_file()
    store=tool/"src/build/catalogue_store.rs"
    rust=Path(os.environ["RUST_TREE"])/"apple/tool/src/build"
    assert store.read_bytes()==(rust/store.name).read_bytes()
    body=store.read_text()
    a=body.index("fn check(entry:")
    b=body.index("pub(super) fn lock(path:")
    helpers=(here/"adapter/store.rs").read_text().replace("fn build_lock(", "pub(super) fn build_lock(")
    body=body[:a]+helpers+"\n"+body[b:]
    a=body.index("    fn prune(&self,")
    b=body.index("\n}",a)
    body=body[:a]+(here/"adapter/prune.rs").read_text()+body[b:]
    body=body[:body.index("pub(super) fn lock(path:")]+(here/"adapter/io.rs").read_text()
    body=body.replace("fs::rename(pending, publication)", "rename_store(pending, publication)")
    bridge="at_bridge" if joined else "at_catalogue"
    body=body.replace("use sha2::{Digest, Sha256};",f"use crate::{bridge} as at_bridge;")
    assert "Sha256" not in body
    store.write_text(body)
    for name in ("catalogue_tests.rs","catalogue_publication_tests.rs"):
        assert (store.parent/name).read_bytes()==(rust/name).read_bytes()
    if joined:
        return
    with (tool/"src/lib.rs").open("a") as lib:
        lib.write('\n#[path = '+json.dumps(str(library/"abi/catalogue.rs"))+'] mod at_catalogue;\n')
    assert not (tool/"build.rs").exists()
    (tool/"build.rs").write_text('''fn main() {
    let work=std::env::var("AT_WORK").unwrap();
    println!("cargo:rustc-link-search=native={work}");
    println!("cargo:rustc-link-lib=static=catalogue");
    println!("cargo:rerun-if-changed={work}/libcatalogue.a");
}
''')



def check(joined=False):
    if not joined:
        install(overlay.work,overlay.work)
    prefix="joined/" if joined else ""
    results=[
        overlay.test("exact-apple-tool",["build::catalogue::tests::catalogue_store_",
            "build::catalogue::tests::catalogue_second_publication_refuses_different_archive_bytes",
            "build::catalogue::tests::catalogue_failed_activation_preserves_already_committed_archives",
            "build::catalogue::tests::catalogue_snapshot_clones_only_committed_entries_and_keeps_writes_private"],prefix+"store.log"),
        overlay.test("exact-apple-tool",["--ignored","--exact",
            "build::catalogue::tests::catalogue_store_keeps_at_most_256_completed_entries"],prefix+"store-cap.log")]
    (overlay.work/(prefix+"store-tests.json")).write_text(json.dumps(results,indent=2)+"\n")
    print(results,flush=True)
    if [r["passed"] for r in results]!=[10,1]:
        raise RuntimeError(f"missing store tests: {results}")
    if not joined:
        assert not any(r["exit"] for r in results)
    return results


if __name__=="__main__":
    check()
