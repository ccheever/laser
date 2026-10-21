//! Parse fake scripts atomically before changing the retained session.
use laser_core::Json;
use laser_pilot::{fault::Trap, session::Completion};

pub(crate) fn parse(request: &Json) -> Result<Vec<Completion>, Trap> {
    let mut script = Vec::new();
    let mut unavailable = Vec::new();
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
                        unavailable.push("net.lose_acknowledgement");
                    } else if let Some(value) = completion.get("resolve_as") {
                        if fields.len() != 1
                            || !matches!(value.as_str(), Some("Committed" | "NotCommitted"))
                        {
                            return Err(malformed("resolve_as requires Committed or NotCommitted"));
                        }
                        unavailable.push("net.resolve_as");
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
                unavailable.push("random.seed");
            }
            "env" => {
                let fields = value
                    .as_object()
                    .ok_or_else(|| malformed("env must be a map of strings"))?;
                if fields.iter().any(|(_, v)| v.as_str().is_none()) {
                    return Err(malformed("env values must be strings"));
                }
                if !fields.is_empty() {
                    unavailable.push("env");
                }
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
                if !seeds.is_empty() {
                    unavailable.push("fs");
                }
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
    if !unavailable.is_empty() {
        unavailable.sort();
        unavailable.dedup();
        // LANE-STUB: Pilot exposes only Response/Error completion installation;
        // lost acknowledgements, resolution, RNG, env and fs seed APIs must land there.
        return Err(Trap::new(
            "E_UNSUPPORTED",
            format!(
                "Pilot fake installation API unavailable for: {}",
                unavailable.join(", ")
            ),
        ));
    }
    Ok(script)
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
    fn new_fake_fields_are_validated_and_fail_without_silently_installing_half_a_script() {
        let request = Json::parse(r#"{"op":"fakes","net":[{"status":200,"body":"ok"},{"lose_acknowledgement":true},{"resolve_as":"Committed"}],"random":{"seed":7},"env":{"MODE":"test"},"fs":[{"path":"input","data":"seed"}]}"#).unwrap();
        let error = parse(&request).unwrap_err();
        assert_eq!(error.code, "E_UNSUPPORTED");
        for name in [
            "net.lose_acknowledgement",
            "net.resolve_as",
            "random.seed",
            "env",
            "fs",
        ] {
            assert!(error.message.contains(name));
        }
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
