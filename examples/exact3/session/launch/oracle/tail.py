"""Replay the input following the failed wait without changing a test."""
import hashlib
import json
import os
from pathlib import Path
from workspace import tree


def diagnostic(run):
    path='session/tests/origin_module.rs'
    source=(Path(os.environ['RUST_TREE'])/path).read_text()
    assert (tree/path).read_text()==source
    case=source.split('fn verifying_accepts_a_concrete_launcher_in_an_arc() {',1)[1].split('\n}',1)[0]
    before=case[:case.index('    let scratch')]
    start=case[case.index('    let app = fixture'):case.index('    shows(&client')]
    start=start.replace('scratch.0','scratch.path()')
    expr=source.split('fn shows(client: &Client, test_id: &str, text: &str) {')[1]
    expr=expr.split('.unwrap();',1)[0]
    query=case[case.index('    let Answer::Calls'):case.index('    assert_eq!(calls.len()')]
    wait=case.split('    shows(&client, ')[1].split(');')[0]
    expected=case.split('calls[0].settled,')[1].split(');')[0].strip()
    driver='''use exact_engine_api::Engine;
use exact_session::{api::{Answer,Op,Until},client::Client,start_app_verifying,Hosts,Started,Starts};
use std::{fs,path::{Path,PathBuf},sync::Arc};
'''+source[source.index('const PLAIN:'):source.index('fn shows(')]
    driver+=source[source.index('fn fixture('):source.index('#[test]')]
    driver+='fn main() {'+before+'    let scratch=tempfile::tempdir().unwrap();\n'+start
    driver+='''    let (test_id,text)=('''+wait+''');
'''+expr+';\n'+query+'''
    let actual=calls.iter().map(|v| &v.settled).collect::<Vec<_>>();
    let wait=answer.err().map(|e| e.message);
    exact_session::close(&session).unwrap();
    handle.join();
    println!("{}",serde_json::json!({"wait":wait,"calls":actual,
        "expected":'''+expected+''',"closed":true}));
}
'''
    example=tree/'session/examples/launch_tail.rs'
    example.write_text(driver)
    try:
        result=run('cargo','run','--quiet','--offline','--locked','-p','exact-session',
                   '--example','launch_tail',cwd=tree)
        reply=json.loads(result.stdout)
        assert reply['closed'] and reply['calls']
        return dict(observation=reply,source_sha256=hashlib.sha256(driver.encode()).hexdigest())
    finally:
        example.unlink()
