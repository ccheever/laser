fn is_globally_routable_v4() {
    crate::k::ibx_ipv4(u32::from(v4)).unwrap()
}
fn is_globally_routable_v6() {
    let n = u128::from(v6);
    crate::k::ibx_ipv6((n >> 64) as u64, n as u64).unwrap()
}
fn is_redirect_status() {
    crate::k::ibx_redirect(status.into()).unwrap()
}
fn strip_cross_origin_credentials() {
    headers.retain(|(name, _)| !crate::k::ibx_sensitive(name.as_bytes()).unwrap());
}
fn fetch() {
    let mut current_url = url.to_owned();
    let code = u32::try_from(method_str.len())
        .ok()
        .map_or(0, |_| crate::k::ibx_method(method_str.as_bytes()).unwrap());
    let mut current_method = code
        .checked_sub(1)
        .and_then(|i| HttpMethod::ALL.get(i as usize))
        .copied()
        .ok_or_else(|| {
            CarrierError::InvalidInput(format!("unsupported HTTP method `{method_str}`"))
        })?;
    let (mut current_headers, mut current_body) = (headers, body);
    let mut previous = None;
    let epoch = self.session.session_epoch();
    for hop in 0.. {
        let origin = parse_http_origin(&current_url)?;
        if previous.as_ref().is_some_and(|p| p != &origin) {
            strip_cross_origin_credentials(&mut current_headers);
        }
        let mut lease = None;
        let mut resolution = None;
        let mut chosen = None;
        let mut received = None;
        let mut failure = None;
        let mut done = 0;
        let resp = loop {
            done = crate::k::ibx_http_step(done, failure.is_some()).unwrap();
            match done {
                1 => {
                    let bytes = current_body.len() as u64;
                    let op = Operation::FetchMethod {
                        origin: origin.clone(),
                        method: current_method,
                    };
                    lease = Some(
                        self.session
                            .authorize_at_epoch(
                                principal,
                                &op,
                                BudgetDebit {
                                    calls: 1,
                                    request_bytes: bytes,
                                    response_bytes: 0,
                                    bytes_out: bytes,
                                    hold_concurrency: true,
                                },
                                Some(epoch),
                            )
                            .map_err(CarrierError::Denied)?,
                    );
                }
                2 => match self.transport.resolve_ips(&origin.host) {
                    Ok(ips) => resolution = Some(ips),
                    Err(err) => failure = Some(err),
                },
                3 | 6 => self
                    .session
                    .debit_response_bytes(lease.as_ref().unwrap(), 0)
                    .map_err(CarrierError::Denied)?,
                4 => {
                    let ips = resolution.take().unwrap();
                    chosen = ips.first().copied();
                    if chosen.is_none() {
                        return Err(CarrierError::Transport(
                            "DNS resolution returned no addresses".into(),
                        ));
                    }
                    for ip in ips {
                        if !self.is_resolved_ip_permitted(principal, &origin, current_method, ip) {
                            let denial = DenialRecord {
                                turn_id: self.session.turn_id(),
                                principal: principal.to_string(),
                                cap: "net.fetch".into(),
                                operation_summary: sanitize_summary(&format!(
                                    "resolved-ip blocked {} -> {ip}",
                                    origin.host
                                )),
                                reason: DenialReason::OutsideGrant,
                                untrusted: true,
                                suggested_minimal_grant: None,
                            };
                            self.session.emit_denial(&denial);
                            return Err(CarrierError::Denied(denial));
                        }
                    }
                    self.session
                        .debit_response_bytes(lease.as_ref().unwrap(), 0)
                        .map_err(CarrierError::Denied)?;
                }
                5 => {
                    let req = HttpRequest {
                        url: current_url.clone(),
                        origin: origin.clone(),
                        method: current_method,
                        headers: current_headers.clone(),
                        body: current_body.clone(),
                    };
                    match self.transport.send_hop(&req, chosen.unwrap()) {
                        Ok(resp) => received = Some(resp),
                        Err(err) => failure = Some(err),
                    }
                }
                7 => {
                    let resp = received.take().unwrap();
                    break HttpResponse {
                        status: resp.status,
                        headers: resp.headers,
                        body: read_response(
                            &self.session,
                            lease.as_ref().unwrap(),
                            resp.body,
                            vm_heap_headroom,
                        )?,
                    };
                }
                9 => return Err(CarrierError::Transport(failure.take().unwrap())),
                _ => unreachable!(),
            }
        };
        let location = find_header(&resp.headers, "location");
        match crate::k::ibx_follow(
            resp.status.into(),
            hop,
            current_method == HttpMethod::Post,
            location.is_some(),
        )
        .unwrap()
        {
            0 => return Ok(resp),
            action @ (1 | 2) => {
                current_url = resolve_redirect_url(&current_url, location.unwrap())?;
                if action == 2 {
                    current_method = HttpMethod::Get;
                    current_body.clear();
                }
                previous = Some(origin);
            }
            3 => return Err(CarrierError::Transport("too many HTTP redirects".into())),
            _ => unreachable!(),
        }
    }
    unreachable!()
}
