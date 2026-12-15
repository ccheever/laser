"""Separate diagnostics for three tests interrupted by syntax changes.

The pinned tests and their reports are never edited. These probes run
only in an additional, temporary integration target, after the suite.
"""
from pathlib import Path


def probes(root):
    tests=root/'session/verify/tests'
    cli=(tests/'cli.rs').read_text()
    cases=(tests/'id_and_enum.rs').read_text()
    q7=(tests/'footprints_and_certify.rs').read_text()
    # Borrow only the CLI harness functions, including schema validation.
    helpers=cli[:cli.index('#[test]')]
    # Exercise all six engine inputs with the current spelling of the
    # guards. Retain the original engine assertions in the extra target.
    guards=cases[cases.index('fn notes_dropped_save_guards_are_caught()'):]
    guards=guards.replace('not pending(detail)','!pending(detail)').replace(
        'not failed(detail)','!failed(detail)').replace(
        ' and !failed(detail)',' && !failed(detail)').replace(
        ' and detail.id',' && detail.id').replace('exact3-1196-guard-','current-guard-')
    assert guards.count('run_case(')==6
    # Keep the original property population. Visit each input independently
    # so one parser refusal cannot hide the following inputs.
    start=q7.index('    let population:')
    inputs=q7[start:q7.index('    ];',start)+6]
    modern=q7[q7.index('fn q7_measurement'):q7.index('#[test]',start)]
    modern=modern.replace(' or ', ' || ').replace('not ', '!')
    return helpers+'''
#[test]
fn bounded_notes() {
    let copy=Copy::of("../../apps/notes","more-bounded");
    let receipt=run(&copy.0,&["verify","--depth","2"]);
    let rows=receipt["result"]["properties"].as_array().unwrap();
    eprintln!("bounded Notes {:?}",rows.iter().map(|v|&v["verdict"]).collect::<Vec<_>>());
    assert!(rows.len()>=3);
}

#[test]
fn save_without_guard() {
    let copy=Copy::of("../../apps/notes","more-save");
    let app=copy.0.join("app.contract");
    let src=std::fs::read_to_string(&app).unwrap();
    let (before,save)=src.split_once("  action save:\\n").unwrap();
    let (_,view)=save.split_once("  view:\\n").unwrap();
    std::fs::write(app,format!("{before}  action save:\\n    send saved = rename(openId, title)\\n  view:\\n{view}")).unwrap();
    let answer=run(&copy.0,&["verify"]);
    let p=&answer["result"]["properties"][0];
    assert_eq!(p["verdict"],"false","{answer}");
    assert_eq!(p["counterexample"]["inputs"],serde_json::json!(["open /notes/1","press save"]));
    assert!(p["detail"].as_str().unwrap().contains("PATCH https://notes.example/notes/1"));
}

#[test]
fn explicit_clear() {
    let copy=Copy::of("../../apps/notes","more-clear");
    let app=copy.0.join("app.contract");
    let src=std::fs::read_to_string(&app).unwrap();
    let guard="if isOpen && (hasDraft || loaded)";
    assert!(src.contains(guard));
    std::fs::write(app,src.replace(guard,&format!("{guard} && title != \\"\\""))).unwrap();
    let receipt=run(&copy.0,&["verify"]);
    let p=&receipt["result"]["properties"][2];
    assert_eq!(p["verdict"],"false","{receipt}");
    assert_eq!(p["counterexample"]["inputs"],serde_json::json!([
        "open /notes/1","type title \\"New title\\"","type title \\"\\"","press save"
    ]));
}

use exact_core_engine::{Compiled, CoreEngine};
use exact_engine_api::{Answered, Engine, Event, Question, Reply, Verdict};
use contract_analyze::{check_only_writes,compute_footprints,FrameVerdict};

#[test]
'''+guards+'''
#[test]
fn visit_all_properties() {
'''+inputs+'''
    let mut refused=Vec::new();
    for (i,(app,text,_)) in population.iter().enumerate() {
        match contract::properties(text) {
            Ok(p)=>assert_eq!(p.len(),1),
            Err(_)=>refused.push((i+1,*app)),
        }
    }
    eprintln!("Q7 visited {} properties, refused {:?}",population.len(),refused);
    assert!(population.len()>=20);
}

#[test]
'''+modern
