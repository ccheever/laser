use api::*;
use serde_json::Value as V;
mod driver;
fn txt(v: &V) -> String {
    v.as_str().unwrap().into()
}
fn strings(v: &V) -> Vec<String> {
    v.as_array()
        .map(|a| a.iter().map(txt).collect())
        .unwrap_or_default()
}
fn list(v: &V) -> &[V] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}
fn u(v: &V) -> u64 {
    v.as_u64().unwrap()
}
fn scope(v: &V) -> Scope {
    [
        Scope::Hostless,
        Scope::Web,
        Scope::Ios,
        Scope::Android,
        Scope::Desktop,
        Scope::Game,
    ]
    .into_iter()
    .find(|s| v == s.as_str())
    .unwrap_or(Scope::Hostless)
}
fn walk(v: &V) -> Walked {
    Walked {
        roots: strings(&v["roots"]),
        depth: u32::try_from(u(&v["depth"])).unwrap(),
        budget: u(&v["budget"]),
        states: u(&v["states"]),
        deepest: u32::try_from(u(&v["deepest"])).unwrap(),
        events: u(&v["events"]),
        cut: u(&v["cut"]),
        merge: match v["merge"].as_str().unwrap() {
            "path" => Merge::Path,
            "key" => Merge::Key,
            _ => Merge::ExactState,
        },
        exact_degraded: strings(&v["exact_degraded"]),
        varied: strings(&v["varied"]),
        fixed: strings(&v["fixed"]),
        elapsed_ms: u(&v["elapsed_ms"]),
    }
}
fn evidence(v: &V) -> Evidence {
    let w = &v["walk"];
    match v["kind"].as_str().unwrap() {
        "of" => Evidence::of(walk(w)),
        "checked" => Evidence::Checked(
            [
                Validation::termination(),
                Validation::frame(),
                Validation::linear_cert(),
                Validation::vm_lowering(),
            ]
            .into_iter()
            .find(|c| w["validator"] == c.validator())
            .unwrap(),
        ),
        "tested" => Evidence::Tested(walk(w)),
        _ => Evidence::Exhaustive(walk(w)),
    }
}
fn replay(v: &V) -> Result<Replayed, String> {
    let a = strings(&v["inputs"]);
    let b = strings(&v["recorded"]);
    let cp = txt(&v["checkpoint"]);
    let r = if v["walk"].is_null() {
        Replayed::observed((&a, &v["first"]), (b, v["again"].clone()), cp)
    } else {
        Counterexample { inputs: a }.replayed(u(&v["walk"]), u(&v["session"]), cp, b)
    }?;
    let t = &v["test"];
    if t.is_null() {
        Ok(r)
    } else {
        r.with_test_contract(
            txt(&t["source"]),
            &strings(&t["inputs"]),
            &txt(&t["checkpoint"]),
        )
    }
}
fn outcome(v: &V) -> Result<Outcome, String> {
    Ok(match v["verdict"].as_str().unwrap() {
        "held" => Outcome::Held {
            evidence: evidence(&v["evidence"]),
        },
        "false" => Outcome::False {
            evidence: evidence(&v["evidence"]),
            counterexample: replay(&v["counterexample"])?,
        },
        _ => Outcome::Unknown {
            obligation: txt(&v["obligation"]),
        },
    })
}
fn claim(v: &V) -> Result<Claim, String> {
    let f = Fact::ALL
        .into_iter()
        .find(|f| v["fact"] == f.name())
        .unwrap();
    let a = strings(&v["assumes"]);
    let d = txt(&v["detail"]);
    Ok(match outcome(v)? {
        Outcome::Unknown { obligation } => Claim::unknown(f, obligation, d).assuming(&a),
        Outcome::Held { evidence } => Claim::held(f, evidence, d, a),
        Outcome::False {
            evidence,
            counterexample,
        } => Claim::refuted(f, evidence, counterexample, d, a),
    }
    .assuming(&strings(&v["assuming"])))
}
fn authored(v: &V) -> Result<Claim<String>, String> {
    Ok(
        Claim::authored(txt(&v["fact"]), outcome(v)?, txt(&v["detail"]))
            .assuming(&strings(&v["assumes"]))
            .assuming(&strings(&v["assuming"])),
    )
}
fn opt(v: &V) -> Option<String> {
    v.as_str().map(String::from)
}
fn json<T: serde::Serialize>(v: T) -> String {
    serde_json::to_string(&v).unwrap()
}
fn answer(v: V) -> Result<String, String> {
    let op = v["op"].as_str().unwrap();
    let display = v["display"] == true;
    let a = &v["value"];
    match op {
        "invocation" => {
            return Ok(json(VerifyInvocation {
                changed_only: v["changed_only"] == true,
                mobile: v["mobile"] == true,
                all: v["all"] == true,
                pseudo_locale: v["pseudo_locale"] == true,
                seed: v["seed"].as_u64(),
            }))
        }
        "walk" => {
            return Ok(if display {
                walk(a).to_string()
            } else {
                json(walk(a))
            })
        }
        "evidence" => return Ok(json(evidence(a))),
        "claim" => {
            return Ok(if display {
                authored(a)?.to_string()
            } else {
                json(authored(a)?)
            })
        }
        "replay" => return Ok(json(replay(&v)?)),
        _ => (),
    }
    let app = txt(&v["app"]);
    let deferred = list(&v["deferred_obligations"])
        .iter()
        .map(|e| DeferredObligation {
            scope: scope(&e["scope"]),
            check: txt(&e["check"]),
            reason: txt(&e["reason"]),
        })
        .collect();
    let r = match op {
        "unavailable" => Receipt::host_unavailable(app, scope(&v["scope"]), txt(&v["reason"])),
        "game" => Receipt::for_game_lane(
            app,
            &txt(&v["pin"]),
            &list(&v["legs"])
                .iter()
                .map(|l| GameArchLeg {
                    arch: txt(&l["arch"]),
                    digest: opt(&l["digest"]),
                    reason: opt(&l["reason"]),
                })
                .collect::<Vec<_>>(),
            deferred,
        ),
        _ => Receipt::with_scope(
            app,
            scope(&v["scope"]),
            strings(&v["world"]),
            list(&v["claims"])
                .iter()
                .map(claim)
                .collect::<Result<_, _>>()?,
            list(&v["properties"])
                .iter()
                .map(authored)
                .collect::<Result<_, _>>()?,
            deferred,
        )?,
    };
    Ok(if v["exit"] == true {
        r.exit_ok().to_string()
    } else if display {
        r.to_string()
    } else {
        json(r)
    })
}
#[cfg(not(harvest))]
mod slice;
fn valid_widths(v: &V) -> bool {
    match v {
        V::Array(items) => items.iter().all(valid_widths),
        V::Object(fields) => fields.iter().all(|(name, value)| {
            if matches!(name.as_str(), "depth" | "deepest") && fields.contains_key("merge") {
                value.as_u64().is_some_and(|n| u32::try_from(n).is_ok())
            } else {
                valid_widths(value)
            }
        }),
        _ => true,
    }
}
fn main() {
    #[cfg(not(harvest))]
    if std::env::args().nth(1).as_deref() == Some("slice") { return slice::run() }
    driver::run(|s| {
        let v = serde_json::from_str(s).ok()?;
        valid_widths(&v).then(|| answer(v).unwrap_or_else(|e| e))
    })
}
