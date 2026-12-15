pub fn parse_style_column(raw: &str) -> Result<StyleColumn, StampError> {
    Ok(match crate::ast::ast_style(raw.as_bytes()).unwrap() {
        1 => StyleColumn::Web,
        2 => StyleColumn::Ios,
        3 => StyleColumn::Mac,
        4 => StyleColumn::Neutral,
        5 => StyleColumn::Material,
        6 => StyleColumn::Terminal,
        _ => {
            return Err(StampError::new(
                "stamp.invalid-style-column",
                crate::refusal(2, raw.as_bytes(), &[]),
            ))
        }
    })
}
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut digest = [0; 64];
    assert_eq!(crate::ast::ast_sha(bytes, &mut digest).unwrap(), 64);
    String::from_utf8(digest.to_vec()).unwrap()
}
impl HostPackManifest {
    pub fn select_template(&self, sdk: SdkTarget) -> Result<&HostTemplate, StampError> {
        let simulator = sdk == SdkTarget::Simulator;
        if !crate::ast::ast_target(self.target.as_bytes(), simulator).unwrap() {
            return Err(StampError::new(
                "stamp.target-mismatch",
                format!(
                    "host pack target `{}` != requested `{}`",
                    self.target,
                    sdk.artifact_target()
                ),
            ));
        }
        let idx = crate::ast::ast_select(&crate::wire::ids(&self.hosts), simulator).unwrap();
        self.hosts
            .get(idx as usize)
            .ok_or_else(|| StampError::new("stamp.manifest-invalid", "no host template found"))
    }
    pub fn validate_schema_and_abi(&self) -> Result<(), StampError> {
        let expected = PlanFormatContract::current();
        let kernel = current_kernel_schema_digest();
        match crate::ast::ast_validate(
            self.schema_version,
            self.plan_format_version,
            exact_plan::FORMAT_VERSION,
            self.plan_format_contract == expected,
            self.kernel_schema_digest.as_bytes(),
            kernel.as_bytes(),
            self.hosts.is_empty(),
        )
        .unwrap()
        {
            0 => {}
            1 => {
                return Err(StampError::new(
                    "stamp.manifest-version",
                    format!(
                        "unsupported schema_version {} (expected {HOST_MANIFEST_SCHEMA_VERSION})",
                        self.schema_version
                    ),
                ))
            }
            2 => {
                return Err(StampError::new(
                    "stamp.abi-mismatch",
                    format!(
                        "plan_format_version {} != {}",
                        self.plan_format_version,
                        exact_plan::FORMAT_VERSION
                    ),
                ))
            }
            3 => {
                return Err(StampError::new(
                    "stamp.abi-mismatch",
                    format!(
                        "plan_format_contract {:?} != {:?}",
                        self.plan_format_contract, expected
                    ),
                ))
            }
            4 => {
                return Err(StampError::new(
                    "stamp.abi-mismatch",
                    format!(
                        "kernel_schema_digest {} != {kernel}",
                        self.kernel_schema_digest
                    ),
                ))
            }
            5 => {
                return Err(StampError::new(
                    "stamp.manifest-invalid",
                    "host manifest declares no templates",
                ))
            }
            _ => unreachable!(),
        }
        for h in &self.hosts {
            match crate::ast::ast_template(
                h.flavor.as_bytes(),
                h.style_column.as_bytes(),
                h.engine.as_bytes(),
                h.core_admission_digest
                    .as_deref()
                    .unwrap_or_default()
                    .as_bytes(),
            )
            .unwrap()
            {
                0 => {}
                1 => {
                    return Err(StampError::new(
                        "stamp.invalid-host-flavor",
                        format!("host `{}` flavor {:?} is not development", h.id, h.flavor),
                    ))
                }
                2 => return Err(h.parse_style_column().unwrap_err()),
                3 => {
                    return Err(StampError::new(
                        "stamp.abi-mismatch",
                        format!(
                            "host `{}` requires core admission digest {CORE_ADMISSION_DIGEST}",
                            h.id
                        ),
                    ))
                }
                _ => unreachable!(),
            }
        }
        Ok(())
    }
}
fn host_text(sdk: SdkTarget, id: u32) -> String {
    let mut b = [0; 64];
    let n = crate::ast::ast_host_text(id, sdk == SdkTarget::Simulator, &mut b).unwrap();
    String::from_utf8(b[..n as usize].to_vec()).unwrap()
}
impl SdkMetadata {
    pub fn default_for(sdk: SdkTarget) -> Self {
        let get = |i| host_text(sdk, i);
        Self {
            name: get(0),
            build: get(1),
            platform_name: get(2),
            platform_version: get(3),
            minimum_os_version: get(4),
            xcode: get(5),
            xcode_build: get(6),
        }
    }
}
fn hex(value: u128, wide: bool) -> String {
    let mut d = [0; 32];
    let n = crate::ast::ast_hex(value as u64, (value >> 64) as u64, wide, &mut d).unwrap();
    String::from_utf8(d[..n as usize].to_vec()).unwrap()
}
pub fn current_kernel_schema_digest() -> String {
    hex(exact_schema::SCHEMA_DIGEST.into(), false)
}
impl PlanFormatContract {
    pub fn for_admitted_mask(admitted: u128) -> Self {
        use exact_plan::table_id as t;
        let opt = t::OPTIONAL_MASK;
        let mut ids = [0; 128];
        let n = crate::ast::ast_contract(
            admitted as u64,
            (admitted >> 64) as u64,
            opt as u64,
            (opt >> 64) as u64,
            u32::try_from(t::COUNT).expect("table count exceeds u32"),
            &mut ids,
        )
        .unwrap();
        Self {
            format_version: exact_plan::FORMAT_VERSION,
            core_digest: hex(exact_plan::FORMAT_DIGEST.into(), false),
            admitted_tables_mask: hex(admitted, true),
            optional_table_digests: ids[..n as usize]
                .iter()
                .map(|&id| {
                    (
                        t::name(id).to_owned(),
                        hex(t::table_digest(id).into(), false),
                    )
                })
                .collect(),
        }
    }
}
impl HostTemplate {
    fn query(&self, pkg: &str, symbol: &str, ibex: bool) -> bool {
        let mut d = vec![];
        for e in &self.surface_set.entries {
            crate::wire::field(&mut d, 1, &e.package_id);
            crate::wire::field(&mut d, 2, &e.symbol_name);
        }
        crate::ast::ast_surface(&d, pkg.as_bytes(), symbol.as_bytes(), ibex).unwrap()
    }
    pub fn supports_surface(&self, package_id: &str, symbol_name: &str) -> bool {
        self.query(package_id, symbol_name, false)
    }
    pub fn has_ibex_runtime(&self) -> bool {
        self.query("", "", true)
    }
}

impl HostPackManifest {
    pub fn load_and_verify(
        host_pack_dir: &Path,
        expected_commit: Option<&str>,
        allow: bool,
        sdk: SdkTarget,
    ) -> Result<VerifiedHost, StampError> {
        let mut manifest: Option<Self> = None;
        let mut template: Option<HostTemplate> = None;
        let mut bundle_dir = PathBuf::new();
        let mut executable_path = PathBuf::new();
        let mut ledger = BTreeMap::new();
        let mut unpinned_host_pack = false;
        let mut actual_sha = String::new();
        let mut state = 0;
        let resolve = |root: &Path, name: &str| join_confined(root, &clean_relative(name)?);
        loop {
            let done = (|| -> Result<(), StampError> {
                match state {
                    0 => (),
                    1 => {
                        manifest = Some(Self::load_metadata_only(&resolve(
                            host_pack_dir,
                            HOST_MANIFEST_REL_PATH,
                        )?)?)
                    }
                    2 => template = Some(manifest.as_ref().unwrap().select_template(sdk)?.clone()),
                    3 => {
                        bundle_dir = resolve(host_pack_dir, &template.as_ref().unwrap().bundle_dir)?
                    }
                    4 => {
                        executable_path =
                            resolve(&bundle_dir, &template.as_ref().unwrap().executable_name)?
                    }
                    5 => actual_sha = sha256_hex(&read_no_follow(&executable_path)?),
                    6 => {
                        let path = resolve(
                            host_pack_dir,
                            template.as_ref().unwrap().ledger_path.as_deref().unwrap(),
                        )?;
                        ledger = serde_json::from_slice(&read_no_follow(&path)?).map_err(|e| {
                            StampError::new("stamp.ledger-invalid", format!("invalid ledger: {e}"))
                        })?;
                    }
                    _ => unreachable!(),
                }
                Ok(())
            })();
            let (actual, expected) = match state {
                1 => (
                    manifest.as_ref().map_or("", |m| m.commit.as_str()),
                    expected_commit.unwrap_or_default(),
                ),
                5 => (
                    actual_sha.as_str(),
                    template.as_ref().unwrap().executable_sha256.as_str(),
                ),
                _ => ("", ""),
            };
            let next = crate::ast::ast_verify_host(
                state,
                done.is_ok(),
                expected_commit.is_some(),
                allow,
                template.as_ref().is_some_and(|h| h.ledger_path.is_some()),
                actual.as_bytes(),
                expected.as_bytes(),
            )
            .unwrap();
            unpinned_host_pack |= next & 256 != 0;
            state = next & 255;
            match state {
                7=>return Ok(VerifiedHost{manifest:manifest.unwrap(),template:template.unwrap(),bundle_dir,executable_path,ledger,unpinned_host_pack}),
                8=>return Err(done.unwrap_err()),
                9=>return Err(StampError::new("stamp.commit-mismatch",format!("host pack commit \x60{actual}\x60 != core \x60{expected}\x60; pass --allow-unpinned-host-pack to override"))),
                10=>return Err(StampError::new("stamp.executable-digest-mismatch",format!("host executable sha256 {actual} != manifest {expected}"))),
                _=>()
            }
        }
    }
}
