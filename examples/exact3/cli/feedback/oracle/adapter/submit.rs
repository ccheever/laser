fn act_send(cwd: &Path, request: &Request) -> Outcome {
    let mut state = [0; 3];
    let mut op = 0;
    let mut completion: Result<u32, String> = Ok(0);
    let mut consent = None;
    let mut meta = None;
    let mut evaluation = None;
    let mut staged = None;
    let mut token = None;
    let mut endpoint = String::new();
    let mut response = String::new();
    let mut status = 0u16;
    let mut body = Value::Null;
    let mut reason = String::new();
    let mut name = String::new();
    let mut disk_id = "";
    loop {
        op = k::xcli_submit(
            false,
            op,
            completion.is_ok(),
            *completion.as_ref().unwrap_or(&0),
            &mut state,
        )
        .unwrap();
        completion = match op {
            1 => {
                let c = effective_consent(cwd);
                let mode = feedback_gate(&c.mode);
                consent = Some(c);
                let sid = request.string("staged");
                disk_id = sid.unwrap_or_default();
                Ok(mode | (u32::from(sid.is_some()) << 2))
            }
            2 => k::xcli_sid(disk_id.as_bytes())
                .unwrap()
                .then_some(0)
                .ok_or_else(String::new),
            3 => {
                let p = feedback_root(cwd)
                    .join("staged")
                    .join(staged_name(Some(disk_id)).unwrap());
                fs::read_to_string(p)
                    .map_err(|e| format!("read staged \x60{disk_id}\x60: {e}"))
                    .and_then(|raw| {
                        serde_json::from_str::<StagedEnvelope>(&raw).map_err(|e| e.to_string())
                    })
                    .map(|s| {
                        let bad = s.payload["sessionId"]
                            .as_str()
                            .is_some_and(|v| !k::xcli_sid(v.as_bytes()).unwrap());
                        staged = Some(s);
                        u32::from(bad)
                    })
            }
            4 => resolve_or_create_active_session(
                cwd,
                consent.as_ref().unwrap().cohort_project_id.clone(),
            )
            .map(|m| {
                meta = Some(m);
                0
            }),
            5 => {
                evaluation = Some(evaluate_session_audit(cwd, meta.as_ref().unwrap()));
                Ok(0)
            }
            6 => {
                let e = evaluation.take().unwrap();
                build_staged(
                    cwd,
                    &e,
                    request.flag("surface"),
                    request.string("repro-url"),
                    request.string("agent"),
                )
                .map(|s| {
                    meta = Some(e.meta);
                    staged = Some(s);
                    0
                })
            }
            7 => {
                token = ingest_token();
                let auto = env::var("EXACT3_FEEDBACK_AUTO_SEND").unwrap_or_default();
                let tty = std::io::stdin().is_terminal() && std::io::stdout().is_terminal();
                let c = consent.as_ref().unwrap();
                let s = staged.as_ref().unwrap();
                let decision = k::xcli_feedback_policy(
                    feedback_gate(&c.mode),
                    auto.as_bytes(),
                    token.is_some(),
                    tty,
                    is_agent_sandbox_env(),
                    c.include_surface,
                    s.payload["tier"].as_u64().unwrap_or(1),
                    s.secret_matches as u64,
                    s.high_entropy_hits as u64,
                )
                .unwrap();
                if (4..=8).contains(&decision) {
                    reason = policy_message(decision)
                }
                Ok(decision)
            }
            8 => prompt_dev_tty(&collector_word(7)).map(u32::from),
            9 => {
                endpoint = collector_endpoint(request.string("endpoint"));
                validate_collector_endpoint(&endpoint).map(|_| 0)
            }
            10 => {
                let url = diary_url(&endpoint, None);
                let bytes =
                    serde_json::to_vec(&staged.as_ref().unwrap().payload).unwrap_or_default();
                let mut headers = vec![("Content-Type", "application/json")];
                if let Some(t) = &token {
                    headers.push(("X-Feedback-Token", t.as_str()))
                }
                curl_request("POST", &url, &headers, Some(&bytes)).map(|(s, b)| {
                    status = s;
                    response = b;
                    u32::from(s)
                })
            }
            11 => serde_json::from_str(&response)
                .map_err(|e| e.to_string())
                .map(|v: Value| {
                    body = v;
                    u32::from(body["id"].is_string())
                        | (u32::from(body["deleteToken"].is_string()) << 1)
                }),
            12 | 13 => write_staged_in(
                cwd,
                if op == 12 { "staged" } else { "outbox" },
                staged.as_ref().unwrap(),
            )
            .map(|p| {
                name = p.display().to_string();
                0
            }),
            14 => seal_session(cwd, meta.as_mut().unwrap()).map(|_| 0),
            15 => {
                let receipt = SentReceipt {
                    id: body["id"].as_str().unwrap().to_owned(),
                    delete_token: body["deleteToken"].as_str().unwrap().to_owned(),
                    session_id: staged.as_ref().unwrap().payload["sessionId"]
                        .as_str()
                        .unwrap_or("")
                        .to_owned(),
                    sent_at: now_rfc3339(),
                    endpoint: std::mem::take(&mut endpoint),
                };
                update_sent_receipts(cwd, |all| {
                    all.push(receipt);
                    Ok(0)
                })
            }
            20 => {
                let id = body["id"].as_str().unwrap();
                return Outcome::new(json!({"action":"send","ok":true,"data":{"id":id,"sent":true}}),format!("Sent feedback diary {id} (delete anytime: exact feedback delete --id {id})"));
            }
            21 => {
                return Outcome::new(
                    json!({"action":"send","ok":true,"data":{"staged":true,"path":name,"reason":reason}}),
                    format!("{reason}.\nStaged at {name}"),
                )
            }
            22 => {
                return Outcome::new(
                    json!({"action":"send","ok":true,"data":{"staged":true,"cancelled":true,"path":name}}),
                    format!("Cancelled; staged at {name}"),
                )
            }
            23 => {
                return Outcome::new(
                    json!({"action":"send","ok":true,"data":{"queued":true,"path":name}}),
                    format!("Collector rate-limited/unavailable; queued in outbox at {name}"),
                )
            }
            25 => return malformed(completion.unwrap_err()),
            29 => {
                return malformed(format!(
                    "queue outbox after HTTP {status}: {}",
                    completion.unwrap_err()
                ))
            }
            30 => return malformed(format!("collector rejected (HTTP {status}): {response}")),
            31 => return malformed("collector response missing id"),
            32 => return malformed("collector response missing deleteToken"),
            33 => {
                return malformed(format!(
                    "record sent receipt \x60{}\x60: {}",
                    body["id"].as_str().unwrap(),
                    completion.unwrap_err()
                ))
            }
            36 | 37 => return malformed(policy_message(op - 34)),
            39 => return malformed(format!("invalid staged session id \x60{disk_id}\x60")),
            40 => {
                return malformed(format!(
                    "invalid sessionId \x60{}\x60 in staged \x60{disk_id}\x60",
                    staged.as_ref().unwrap().payload["sessionId"]
                        .as_str()
                        .unwrap()
                ))
            }
            _ => unreachable!("unexpected send operation {op}"),
        };
    }
}
fn receipt_matches(id: &str, all: &[SentReceipt]) -> (usize, Vec<u8>) {
    let mut g = vec![];
    for rec in all {
        g.extend_from_slice(&(rec.id.len() as u32).to_le_bytes());
        g.extend_from_slice(rec.id.as_bytes());
    }
    let mut mask = vec![0; all.len()];
    let index = k::xcli_receipt_matches(id.as_bytes(), &g, &mut mask).unwrap();
    (index.try_into().unwrap(), mask)
}
fn act_delete(cwd: &Path, request: &Request) -> Outcome {
    let mut state = [0; 3];
    let mut op = 0;
    let mut completion: Result<u32, String> = Ok(0);
    let mut id = "";
    let mut endpoint = String::new();
    let mut receipt: Option<SentReceipt> = None;
    let mut response = String::new();
    let mut status = 0u16;
    loop {
        op = k::xcli_submit(
            true,
            op,
            completion.is_ok(),
            *completion.as_ref().unwrap_or(&0),
            &mut state,
        )
        .unwrap();
        completion = match op {
            19 => request
                .string("id")
                .map(|v| {
                    id = v;
                    0
                })
                .ok_or_else(String::new),
            16 => {
                let root = feedback_root(cwd);
                with_file_lock(&root.join(".sent.lock"), || {
                    read_sent_receipts(&root.join("sent.json"))
                })
                .map(|all| {
                    let (slot, _) = receipt_matches(id, &all);
                    if slot > 0 {
                        receipt = Some(all.into_iter().nth(slot - 1).unwrap())
                    }
                    slot.try_into().unwrap()
                })
            }
            17 => k::xcli_sid(id.as_bytes())
                .unwrap()
                .then_some(0)
                .ok_or_else(String::new),
            9 => {
                endpoint = request
                    .string("endpoint")
                    .unwrap_or(&receipt.as_ref().unwrap().endpoint)
                    .to_owned();
                validate_collector_endpoint(&endpoint).map(|_| 0)
            }
            10 => {
                let url = diary_url(&endpoint, Some(id));
                curl_request(
                    "DELETE",
                    &url,
                    &[(
                        "X-Delete-Token",
                        receipt.as_ref().unwrap().delete_token.as_str(),
                    )],
                    None,
                )
                .map(|(s, b)| {
                    status = s;
                    response = b;
                    u32::from(s)
                })
            }
            18 => update_sent_receipts(cwd, |all| {
                let (_, mask) = receipt_matches(id, all);
                let mut iter = mask.into_iter();
                all.retain(|_| iter.next().unwrap() == 0);
                Ok(0)
            }),
            24 => {
                return Outcome::new(
                    json!({"action":"delete","ok":true,"data":{"deleted":true,"id":id}}),
                    format!("Deleted feedback diary \x60{id}\x60."),
                )
            }
            25 => return malformed(completion.unwrap_err()),
            26 => {
                return malformed("\x60exact feedback delete\x60 requires \x60--id <diary-id>\x60")
            }
            27 => return malformed(format!("no stored receipt for \x60{id}\x60")),
            28 => return malformed(format!("invalid diary id \x60{id}\x60")),
            34 => {
                return malformed(format!(
                    "update sent receipts after deleting \x60{id}\x60: {}",
                    completion.unwrap_err()
                ))
            }
            35 => return malformed(format!("delete rejected (HTTP {status}): {response}")),
            _ => unreachable!("unexpected delete operation {op}"),
        };
    }
}
