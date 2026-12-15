use super::{ca, emit, Doc};
use contract_syntax::ast::vnext::{AssertScenarioDecl, AssertStep};
use contract_syntax::*;
use contract_types::{Checked, Ty};
use std::collections::BTreeMap;

include!("cli_wrapper.rs");

fn checked(f: &File) -> Checked<'_> {
    contract_types::check_all(f, false, contract_lower::tags::style, None).unwrap()
}

pub fn members() {
    for arg in [
        "pair.a",
        "pair.b",
        "flag ? pair.a : 2",
        "[pair.a]",
        "some(pair.b)",
        "holder.item.b",
        "holder.enabled",
    ] {
        let f=parse(&format!("type Pair = {{ a: number, b: string }}\ntype Holder = {{ item: Pair, enabled: bool }}\ncomponent App:\n  state pair = Pair(a=1, b=\"ok\")\n  state holder = Holder(item=pair, enabled=true)\n  state flag = true\n  action go:\n    flag = false\n  view:\n    button \"go\" press=go({arg})\n")).unwrap();
        let ck = checked(&f);
        let d = Doc::checked(&ck);
        let e = ca::check_all(&ck).unwrap_err();
        assert!(!e[0].message.contains("<type>"), "{arg} {e:?}");
        emit(7, &d, e);
        emit(8, &d, vec![ca::check(&ck).unwrap_err()]);
    }
}

pub fn scenarios() {
    for (more, rejected) in [
        ("", false),
        ("\n    n = n + 1", true),
        (
            "\n    n = n + 1\n  action second:\n    n = 0\n    n = n + 2",
            true,
        ),
    ] {
        let f=parse(&format!("component App:\n  view:\n    Counter(step=1)\ncomponent Counter:\n  props:\n    step: number\n  state n = 0\n  action add(x: number):\n    n = n + x{more}\n  view:\n    button \"ok\" press=add(1)\nassert Counter(step=2):\n  do add(4)\n  expect n === 4\n")).unwrap();
        let ck = checked(&f);
        let sc = &f.assert_scenarios()[0];
        let target = f
            .components
            .iter()
            .position(|c| c.name == sc.component)
            .unwrap();
        let (wrapper, _) = build_wrapper_file(&ck, target, sc);
        assert_eq!(wrapper.components[0].name, "__AssertHost_Counter");
        let ck = checked(&wrapper);
        let errors = ca::check_all(&ck).err().unwrap_or_default();
        assert_eq!(!errors.is_empty(), rejected);
        if more.contains("second") {
            assert!(errors.len() >= 2)
        }
        emit(7, &Doc::checked(&ck), errors);
    }
}
