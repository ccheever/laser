"""Compare additional private calls in two temporary workspaces."""
from pathlib import Path
import hashlib, re, shutil

def exercise(r,w,overlay,extra,run,observed):
    scratch=w/'stock'
    for tree in ('game','gpu','android','apple'):
        shutil.copytree(r.parent/tree,scratch/tree,symlinks=True,ignore=shutil.ignore_patterns('target','.git'))
    shutil.copyfile(r.parent/'rust-toolchain.toml',scratch/'rust-toolchain.toml')
    def sample(game,invoke,env):
        travel=game/'session/src/devices/travel.rs'
        with travel.open('a') as file:
            if game!=scratch/'game':
                # The bridge uses one effect loop for both operations.
                file.write("""
#[cfg(test)]
impl WheelTravel {
    fn axis(&mut self) -> [f32; 2] { self.run(true).0 }
    fn flush(&mut self) -> [i32; 2] { self.run(false).1 }
}
""")
            file.write('\n'+Path('oracle/probe.rs').read_text())
        with (game/'session/src/deliver.rs').open('a') as file:
            file.write('\n'+Path('oracle/probe_delivery.rs').read_text())
        with (game/'session/src/live.rs').open('a') as file:
            file.write('''
#[test]
fn session_audit_probe_wall() {
    assert!((0.0..=1.0).contains(&wall_phase()));
}
''')
        with (game/'session/src/report.rs').open('a') as file:
            file.write('''
#[cfg(test)]
mod audit_report {
    include!("../tests/unit/report.rs");
    #[test]
    fn session_audit_probe_report() {
        let mut report=template_report();
        report.seen[0].placed=Placed::new([0., -1., 2.5, 3.], 0.5).tint([64, 32, 16, 255]);
        let bytes=super::bytes(report, &mut SortScratch::new());
        assert_eq!(bytes.first(), Some(&0));
        println!("AUDIT report {}", String::from_utf8(bytes[1..].to_vec()).unwrap());
    }
}
''')
        out=invoke('cargo','test','--offline','--locked','-p','exact-game-session','--lib',
                   'session_audit_probe','--','--nocapture','--test-threads=1',cwd=game,extra=env)
        assert '4 passed' in out
        rows=re.findall(r'AUDIT ([^\n]+)',out)
        assert len(rows)==6,rows
        return sorted(rows,key=lambda row:row.startswith("report "))
    expected=sample(scratch/'game',run,dict(CARGO_TARGET_DIR=str(w/'stock-build')))
    actual=sample(overlay/'game',observed,extra)
    assert expected==actual,(expected,actual)
    return dict(values=expected[:-1],report_sha256=hashlib.sha256(expected[-1].encode()).hexdigest())
