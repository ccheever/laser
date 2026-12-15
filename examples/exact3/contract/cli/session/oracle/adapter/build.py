"""Stage an isolated mirror. Cargo sees the original manifests, fixtures and tests."""
import os
import hashlib
import sys
from pathlib import Path
import shutil
import subprocess

source=Path(os.environ["RUST_TREE"]).resolve()
work=Path(os.environ["CARGO_TARGET_DIR"]).resolve()/"contract-session"
here=Path(__file__).resolve().parent
mirror=work/"sdk"
bindings=work/"libsession_bindings.rlib"
owners={"cache.rs","session.rs","cx.rs","retained.rs"}


def stage():
    # SDK ownership checks compare canonical prefixes. A symlink farm
    # would make pinned packages appear to have escaped the SDK.
    if not mirror.exists():
        stage_root=work/("copy-"+str(os.getpid()))
        if sys.platform=="darwin" and not (source/"target").exists() and not (source/".git").exists():
            subprocess.run(["cp","-cRp",source,stage_root],check=True)
        else:
            def exclude(directory,names):
                return {"target",".git"} if Path(directory)==source else set()
            shutil.copytree(source,stage_root,symlinks=True,ignore=exclude)
        stage_root.rename(mirror)
    # Keep the generated unsafe FFI in an independent crate. The CLI itself
    # continues to forbid unsafe code.
    subprocess.run(["rustc","--edition=2024","--crate-type=rlib","--crate-name=session_bindings",
                    "-O","abi/session.rs","-L",".","-lstatic=session","-o",bindings],cwd=work,check=True)
    for name in owners:
        dst=mirror/"contract/cli/src"/name
        assert not dst.is_symlink()
        template=(source/"contract/cli/src"/name).read_text()
        code=adapt(name,template)
        if name=="cache.rs":
            # Cargo cannot see a change to a library supplied by the wrapper.
            stamp=hashlib.sha256((work/"session.lsrk").read_bytes()+(work/"abi/session.rs").read_bytes()+
                                 (work/"libsession.a").read_bytes()).hexdigest()
            code+="\n// K library "+stamp+"\n"
        if not dst.exists() or dst.read_text()!=code:
            dst.write_text(code)


def replace(s,a,b):
    assert s.count(a)==1,a
    return s.replace(a,b)


def adapt(name,s):
    if name=="cache.rs":
        stats=s[s.index("/// Session-scoped parse/design"):s.index("/// Layer 1 content")]
        return stats+(here/name).read_text()
    if name=="cx.rs":
        s=s[:s.index("pub(crate) fn contract_key(")]+(here/"keys.rs").read_text()
        s=replace(s,"self.verification_entry.as_deref() == Some(app)",'''let mut view=k::cli_cx_empty().unwrap();
        view.verification_entry=if self.verification_entry.is_some(){0}else{u32::MAX};
        k::cli_cx_is_verification_edit(&view,u32::from(self.verification_entry.as_deref()!=Some(app))).unwrap()''')
        s=replace(s,'''self.held_contract_text(&key)
            .or_else(|| self.held_contract_text(path))''','''crate::session::lookup(&self.contract_overlays,path,&key).map(str::to_owned)''')
        return s
    if name=="retained.rs":
        s=replace(s,'''parses
            && offered.mapped == mapped
            && offered.strings == *strings
            && offered.file == cleared(file)''','''k::cli_retention_matches(parses,offered.mapped==mapped,
            offered.strings==*strings,offered.file==cleared(file)).unwrap()''')
        s=replace(s,'let surfaces = stop == Stop::Refusal;', 'let surfaces=k::cli_retention_surfaces(stop as u32).unwrap();')
        s=replace(s,'''*kept = match state.reused {
        true => state.kept,
        false => state.offered,
    };''','''*kept = [state.offered,state.kept].into_iter().nth(
        k::cli_retention_returned(state.reused,0,1).unwrap() as usize).unwrap();''')
        return s+'\nuse session_bindings::ffi as k;\n'
    s=replace(s,'''paths.sort_unstable();
        paths.dedup();''','''paths=observe(paths);''')
    s=replace(s,'''if canon != raw {
            self.contract_overlays.insert(raw, text.clone());
        }
        self.contract_overlays.insert(canon, text);''','''let pair=[raw,canon];
        let mut entries=[0;4];
        let key=u32::from(pair[0]!=pair[1]);
        let n=k::cli_compile_session_set_contract_overlay(&mut entries,0,0,key,0).unwrap();
        for entry in entries[..2*n as usize].chunks_exact(2) {
            self.contract_overlays.insert(pair[entry[0] as usize].clone(),text.clone());
        }''')
    s=replace(s,'''self.contract_overlays
            .get(&key)
            .or_else(|| self.contract_overlays.get(path))
            .map(Arc::as_ref)''','''lookup(&self.contract_overlays,path,&key)''')
    s=replace(s,'''(*held == key).then_some(text.as_ref())''','''let result=k::cli_compile_session_design_overlay(&[0,0],u32::from(*held!=key)).unwrap();
        (result==0).then_some(text.as_ref())''')
    return s+(here/"views.rs").read_text()


if __name__=="__main__":
    stage()
