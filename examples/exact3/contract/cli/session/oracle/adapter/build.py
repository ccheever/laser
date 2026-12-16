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


def copy_sdk(mirror):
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


def stage():
    copy_sdk(mirror)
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
        s=replace(s,"pub(crate) struct CompileCx<'a> {","pub(crate) struct CompileCx<'a> {\n    pub(crate) checked_generation: u32,")
        s=s[:s.index("pub(crate) fn contract_key(")]+(here/"keys.rs").read_text()
        s=replace(s,"self.verification_entry.as_deref() == Some(app)",'''let mut view=k::cli_cx_empty().unwrap();
        view.verification_entry=if self.verification_entry.is_some(){0}else{u32::MAX};
        k::cli_cx_is_verification_edit(&view,u32::from(!self.verification_entry.as_deref().is_some_and(|p|equal(p,app)))).unwrap()''')
        s=replace(s,'''self.held_contract_text(&key)
            .or_else(|| self.held_contract_text(path))''','''crate::session::lookup(&self.contract_overlays,path,&key).map(str::to_owned)''')
        s=replace(s,"self.contract_overlays.get(key).map(|s| s.to_string())",
                  "crate::session::lookup(&self.contract_overlays,key,key).map(str::to_owned)")
        assert s.count("*p == key")==2
        s=s.replace(".filter(|(p, _)| *p == key)",".filter(|(p, _)| design_matches(p,&key,true))")
        s=s.replace("*p == key","design_matches(p,&key,false)").replace("*held == key","design_matches(held,&key,false)")
        s=replace(s,'let cache = self.cache.as_deref_mut()?;',"""let cache = self.cache.as_deref_mut()?;
        if k::cli_cx_cache_loan(&cache.owner,false).unwrap()==u32::MAX { return None; }""")
        s=replace(s,'if let Some(cache) = self.cache.as_deref_mut() {',
                  'if let Some(cache) = self.cache.as_deref_mut().filter(|c| k::cli_cx_cache_loan(&c.owner,true).unwrap()!=u32::MAX) {')
        s=replace(s,'self.policy.as_ref().map(|p| p.root.as_path())',"""let mut view=k::cli_cx_empty().unwrap();
        view.policy=self.policy.as_ref().map_or(u32::MAX, |_|0);
        (k::cli_cx_policy_root(&view,0).unwrap()!=u32::MAX).then(||self.policy.as_ref().unwrap().root.as_path())""")
        return s
    if name=="retained.rs":
        s=replace(s,'    mapped: bool,\n    types: Types,','    pub(crate) row: k::CliKept,\n    types: Types,')
        s=(s[:s.index("/// Per-build retention state")]+(here/"retention.rs").read_text()+
           s[s.index("/// `file` as types"):])
        assert s.count("    let prev = cx\n        .retention")==2
        s=s.replace("    cx.retention = prev;", "    cx.checked_generation=state.generation;\n    cx.retention = prev;")
        for args in ("offered, StopMode::RetentionOnly", "kept.take(), stop_mode"):
            s=replace(s, "RetentionState::new("+args+")", "RetentionState::new("+args+", cx.checked_generation)")
        s=replace(s,'let surfaces = stop == Stop::Refusal;', 'let surfaces=k::cli_retention_surfaces(stop as u32).unwrap();')
        s=replace(s,'''*kept = match state.reused {
        true => state.kept,
        false => state.offered,
    };''','''*kept = match k::cli_return_loan(&state.state).unwrap() {
        0 => state.offered,
        1 => state.kept,
        u32::MAX => None,
        _ => unreachable!(),
    };''')
        s=replace(s,'    Retained {\n        retention: state.capture.retention,','''    let result=k::cli_retention_finish(&state.state,0,0,0,0).unwrap();
    Retained {
        retention: state.capture.retention,''')
        s=replace(s,'kept: state.kept,','kept: (result.kept!=u32::MAX).then(||state.kept.unwrap()),')
        s=replace(s,'reused: state.reused,\n        stale: state.stale,','reused: result.reused!=0,\n        stale: result.stale!=0,')
        s=replace(s,'paths: state.paths,','paths: state.paths.ordered(),')
        s=replace(s,'first: result.err().and_then(|all| all.into_iter().next()),','first: result.err().and_then(|all| { let selected=k::cli_retention_result(&state.state, u32::try_from(all.len()).unwrap()).unwrap(); all.into_iter().nth(selected.first as usize) }),')
        s=replace(s,'std::env::var_os("EXACT_FORMA_RETENTION_VERIFY").is_some()','k::cli_verifying(std::env::var_os("EXACT_FORMA_RETENTION_VERIFY").map_or(u32::MAX, |_|0)).unwrap()')
        s=s.replace('reused: state.reused,','reused: state.state.reused!=0,')
        return s
    from session_stage import adapt_session
    return adapt_session(s,here)


if __name__=="__main__":
    stage()
