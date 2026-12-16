"""Link the generated projection owner in the disposable Cargo workspace."""
from pathlib import Path
import json
import os
import shutil
import subprocess
from run import run, scratch, laser

folder=Path(__file__).parent

def build():
    shutil.copyfile(folder.parent/"buffer.lsrk",scratch/"buffer.lsrk")
    info=json.loads(run(laser,"build","buffer.lsrk","--owner","TeItemizeBuffer","--release",
                        "--lean","--emit-abi","glyph_owner","--static-lib","libitemize_buffer.a","--json"))
    assert info["verification_mode"]=="lean4"
    approved=info["lean_ir"]["approved"]
    data=dict(approved=approved,residual=info["lean_ir"]["total"]-approved)
    (scratch/"buffer.json").write_text(json.dumps(data))
    return data

def stage(engine):
    build()
    root=engine.parents[2]
    package=root/"itemize_owner"
    package.mkdir(exist_ok=True)
    (package/"Cargo.toml").write_text('[package]\nname="itemize-owner"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n')
    binding=(scratch/"glyph_owner/buffer.rs").read_text()
    (package/"lib.rs").write_text(binding+'\n#[link(name="itemize_buffer",kind="static")] extern "C" {}\n')
    crate=engine.parent/"Cargo.toml"
    crate.write_text(crate.read_text().replace("[dependencies]",'[dependencies]\nitemize-owner = { path = "../../itemize_owner" }'))
    lock=root/"Cargo.lock"
    old=lock.read_text()
    i=old.index("dependencies = [",old.index('name = "exact-text"'))
    lock.write_text(old[:i]+old[i:].replace(' "libm",',' "itemize-owner",\n "libm",',1)+
                    '\n[[package]]\nname = "itemize-owner"\nversion = "0.1.0"\n')

def test_owner():
    build()
    shutil.copyfile(scratch/"glyph_owner/buffer.rs",scratch/"owner_binding.rs")
    shutil.copyfile(folder/"owner.rs",scratch/"owner.rs")
    run("rustc","--edition=2021","-O","-L","native=.","-l","static=itemize_buffer",
        "owner.rs","-o","owner_test")
    assert run("./owner_test").strip()=="owner ok"

if __name__=="__main__": test_owner()
