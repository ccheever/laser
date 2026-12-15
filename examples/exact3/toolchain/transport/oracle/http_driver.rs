#[allow(clippy::too_many_arguments)]
fn xtc_attempt(
    url: &str,
    path_label: &str,
    limit: u64,
    timeout: Duration,
    unavailable: &'static str,
    bounds: &'static str,
    allow_loopback_http: bool,
    dev_ca_bundle: Option<&Path>,
    optional: bool,
) -> Result<Option<Vec<u8>>> {
    let mut deadline: Option<Deadline> = None;
    let mut tls = None;
    let mut remaining = None;
    let mut response = None;
    crate::xtc_transport::attempt(optional, path_label, unavailable, |op, config| {
        match op {
            1 => validate_origin_url(url, allow_loopback_http)?,
            2 => deadline = Some(Deadline::after(timeout, path_label)?),
            3 => {
                let end = deadline.unwrap();
                let loaded = crate::xtc_transport::roots(
                    url,
                    path_label,
                    dev_ca_bundle,
                    cfg!(target_os = "macos"),
                    || std::env::var_os("SSL_CERT_FILE").map(PathBuf::from),
                    |path, object, fix| {
                        let reader = object.clone();
                        end.run(&object, move || read_ca_bundle(&path, &reader, &fix, end))
                    },
                )?;
                let roots = match loaded {
                    Some(certs) => ureq::tls::RootCerts::Specific(Arc::new(certs)),
                    None => ureq::tls::RootCerts::PlatformVerifier,
                };
                tls = Some(ureq::tls::TlsConfig::builder().root_certs(roots).build());
            }
            4 => remaining = Some(deadline.unwrap().remaining(path_label)?),
            5 => {
                let bound = |bit: u64| (config[0] & bit != 0).then_some(remaining.unwrap());
                assert_eq!(config[2] & 4, 0, "proxy lookup is not supported");
                let agent = ureq::Agent::config_builder()
                    .proxy(None)
                    .max_redirects(config[1].try_into().unwrap())
                    .max_redirects_will_error(config[2] & 1 != 0)
                    .http_status_as_error(config[2] & 2 != 0)
                    .timeout_global(bound(1))
                    .timeout_connect(bound(2))
                    .timeout_recv_response(bound(4))
                    .timeout_recv_body(bound(8))
                    .tls_config(tls.take().unwrap())
                    .build()
                    .new_agent();
                response = Some(
                    agent
                        .get(url)
                        .call()
                        .map_err(|err| map_error(err, path_label, unavailable))?,
                );
            }
            6 => {
                let mut response = response.take().unwrap();
                let headers = response
                    .headers()
                    .get_all("content-length")
                    .iter()
                    .map(|v| v.as_bytes().to_owned())
                    .collect::<Vec<_>>();
                return crate::xtc_transport::response(
                    response.status().as_u16(),
                    &headers,
                    response.body_mut().as_reader(),
                    path_label,
                    limit,
                    unavailable,
                    bounds,
                    |err| {
                        err.get_ref()
                            .and_then(|e| e.downcast_ref::<ureq::Error>())
                            .map(|e| map_error_ref(e, path_label, unavailable))
                    },
                );
            }
            _ => unreachable!(),
        }
        Ok(None)
    })
}
