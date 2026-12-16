"""Change one carrier probe at a time, retaining the failing case's assertions."""
import hashlib
import json
import os
from pathlib import Path
from workspace import tree


def carrier_controls(run):
    name='session/tests/origin_module.rs'
    source=(Path(os.environ['RUST_TREE'])/name).read_text()
    assert (tree/name).read_text()==source
    case=source.split('fn verifying_accepts_a_concrete_launcher_in_an_arc() {',1)[1].split('\n}',1)[0]
    case=case.replace('Scratch::new("concrete-launcher")','tempfile::tempdir().unwrap()')
    case=case.replace('scratch.0','scratch.path()')
    anchor='    let session = scratch.path().join("session");'
    assert case.count(anchor)==1
    case=case.replace(anchor,'''    if marker {
        fs::create_dir(app.join("data")).unwrap();
        fs::write(app.join("data/Cargo.toml"), "").unwrap();
    } else {
        fs::remove_file(app.join("app.ts")).unwrap();
    }
'''+anchor)
    driver='''use exact_engine_api::Engine;
use exact_session::{api::{Answer,Op,Until},client::Client,start_app_verifying,Hosts,Started,Starts};
use std::{fs,path::{Path,PathBuf},sync::Arc};
'''+source[source.index('const PLAIN:'):source.index('#[test]')]
    driver+='fn run(marker: bool) {'+case+'''
    println!("{}",serde_json::json!({"marker":marker,"settled":calls[0].settled}));
}
fn main() {
    run(false);
    run(true);
}
'''
    example=tree/'session/examples/launch_routes.rs'
    example.write_text(driver)
    try:
        result=run('cargo','run','--quiet','--offline','--locked','-p','exact-session',
                   '--example','launch_routes',cwd=tree)
        observations=[json.loads(line) for line in result.stdout.splitlines()]
        assert [r['marker'] for r in observations]==[False,True]
        assert all(r['settled']==observations[0]['settled'] for r in observations)
        assert (tree/name).read_text()==source
        return dict(observations=observations,driver_sha256=hashlib.sha256(driver.encode()).hexdigest(),
                    test_sha256=hashlib.sha256(source.encode()).hexdigest())
    finally:
        example.unlink()
