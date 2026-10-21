//! Parse fake scripts atomically before changing the retained session.
use laser_core::Json;
use laser_pilot::{
    fault::Trap,
    session::{Completion, FakeState},
};

pub(crate) fn parse(request: &Json) -> Result<(Vec<Completion>, FakeState), Trap> {
    let mut script = Vec::new();
    let mut state = FakeState::default();
    for (key, value) in request.as_object().unwrap() {
        match key.as_str() {
            "id" | "op" | "generation" => (),
            "net" => {
                for completion in value
                    .as_array()
                    .ok_or_else(|| malformed("net must be a list of completions"))?
                {
                    let fields = completion
                        .as_object()
                        .ok_or_else(|| malformed("net completion must be an object"))?;
                    if let Some(value) = completion.get("lose_acknowledgement") {
                        if fields.len() != 1 || value.as_bool() != Some(true) {
                            return Err(malformed(
                                "lose_acknowledgement requires true and no other completion fields",
                            ));
                        }
                        script.push(Completion::LoseAcknowledgement);
                    } else if let Some(value) = completion.get("resolve_as") {
                        if fields.len() != 1
                            || !matches!(value.as_str(), Some("Committed" | "NotCommitted"))
                        {
                            return Err(malformed("resolve_as requires Committed or NotCommitted"));
                        }
                        script.push(Completion::Resolve {
                            committed: value.as_str() == Some("Committed"),
                        });
                    } else if let Some(error) = completion.get("error") {
                        if fields.len() != 1 {
                            return Err(malformed(
                                "completion cannot contain both error and response or unknown fields",
                            ));
                        }
                        script.push(Completion::Error(
                            error
                                .as_str()
                                .ok_or_else(|| malformed("error must be a string"))?
                                .to_string(),
                        ));
                    } else {
                        if fields.len() != 2 {
                            return Err(malformed("response requires exactly status and body"));
                        }
                        let status = completion
                            .get("status")
                            .and_then(Json::as_i64)
                            .ok_or_else(|| malformed("status must be an integer"))?;
                        let body = completion
                            .get("body")
                            .and_then(Json::as_str)
                            .ok_or_else(|| malformed("body must be a string"))?
                            .as_bytes()
                            .to_vec();
                        script.push(Completion::Response { status, body });
                    }
                }
            }
            "random" => {
                let fields = value
                    .as_object()
                    .ok_or_else(|| malformed("random requires {seed: integer}"))?;
                if fields.len() != 1
                    || value
                        .get("seed")
                        .and_then(Json::as_i64)
                        .is_none_or(|s| s < 0)
                {
                    return Err(malformed("random.seed must be a nonnegative integer"));
                }
                state.random_seed = Some(value.get("seed").and_then(Json::as_i64).unwrap() as u64);
            }
            "env" => {
                let fields = value
                    .as_object()
                    .ok_or_else(|| malformed("env must be a map of strings"))?;
                if fields.iter().any(|(_, v)| v.as_str().is_none()) {
                    return Err(malformed("env values must be strings"));
                }
                state.env = Some(
                    fields
                        .iter()
                        .map(|(k, v)| (k.clone(), v.as_str().unwrap().to_owned()))
                        .collect(),
                );
            }
            "fs" => {
                let seeds = value
                    .as_array()
                    .ok_or_else(|| malformed("fs must be a list of {path,data} seeds"))?;
                for seed in seeds {
                    if seed.as_object().is_none_or(|f| f.len() != 2)
                        || seed.get("path").and_then(Json::as_str).is_none()
                        || seed.get("data").and_then(Json::as_str).is_none()
                    {
                        return Err(malformed("fs seed requires exactly string path and data"));
                    }
                }
                state.fs = Some(
                    seeds
                        .iter()
                        .map(|seed| {
                            (
                                seed.get("path").and_then(Json::as_str).unwrap().to_owned(),
                                seed.get("data")
                                    .and_then(Json::as_str)
                                    .unwrap()
                                    .as_bytes()
                                    .to_vec(),
                            )
                        })
                        .collect(),
                );
            }
            "console" if value == &Json::Null || value.as_array() == Some(&[]) => (),
            _ => {
                return Err(Trap::new(
                    "E_UNSUPPORTED",
                    format!("fake capability or field `{key}`"),
                ));
            }
        }
    }
    Ok((script, state))
}
fn malformed(message: &str) -> Trap {
    Trap::new("E_UNEXPECTED_TOKEN", message)
}

// LANE-STUB: remove this spelling adapter when Pilot renames its census field.
pub(crate) fn retention(mut value: Json) -> Json {
    if let Json::Object(fields) = &mut value {
        for (key, _) in fields {
            if key == "orphan_cycles" {
                *key = "unreachable_cycles".into();
            }
        }
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fake_fields_are_validated_before_installing_any_state() {
        let request = Json::parse(r#"{"op":"fakes","net":[{"status":200,"body":"ok"},{"lose_acknowledgement":true},{"resolve_as":"Committed"}],"random":{"seed":7},"env":{"MODE":"test"},"fs":[{"path":"input","data":"seed"}]}"#).unwrap();
        let (script, state) = parse(&request).unwrap();
        assert_eq!(script.len(), 3);
        assert_eq!(state.random_seed, Some(7));
        assert_eq!(state.env.unwrap()["MODE"], "test");
        assert_eq!(state.fs.unwrap()[0], ("input".into(), b"seed".to_vec()));
        for text in [
            r#"{"net":[{"lose_acknowledgement":false}]}"#,
            r#"{"net":[{"resolve_as":"rollback"}]}"#,
            r#"{"random":{"seed":-1}}"#,
            r#"{"env":{"MODE":2}}"#,
            r#"{"fs":[{"path":"input"}]}"#,
        ] {
            assert_eq!(
                parse(&Json::parse(text).unwrap()).unwrap_err().code,
                "E_UNEXPECTED_TOKEN"
            );
        }
    }
}
