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
                format!("unknown host style_column {:?}", raw.to_ascii_lowercase()),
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
