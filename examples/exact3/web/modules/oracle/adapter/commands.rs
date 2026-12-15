pub(crate) fn command(
    &self,
    plan: &Plan,
    name: &str,
    args: &[String],
) -> Result<Option<String>, String> {
    let mut failure = false;
    let command = crate::kw::text("command", |dst| {
        let n = crate::kw::k::web_modules_command(
            self.clipboard.is_some().into(),
            name.as_bytes(),
            self.clipboard.as_deref().unwrap_or_default().as_bytes(),
            args.len().try_into().unwrap(),
            args.first().map_or(&[][..], |s| s.as_bytes()),
            dst,
        )?;
        failure = n == -5;
        Ok(if failure { 0 } else { n })
    });
    if failure {
        return Err("copyText needs one text argument".into());
    }
    if command.is_empty() {
        self.call(plan, name, args)
    } else {
        Ok(Some(command))
    }
}
pub(crate) fn call(
    &self,
    plan: &Plan,
    name: &str,
    args: &[String],
) -> Result<Option<String>, String> {
    let Some(&index) = self.ops.get(name) else {
        return Ok(None);
    };
    let row = &plan.modules[index];
    let values = crate::app_data::esm::source_arguments(plan, name, args)?;
    let cmd = serde_json::from_str::<Value>(plan.str(row.substitute))
        .ok()
        .and_then(|v| v.get("viewCommand").map(Value::to_string))
        .unwrap_or_default();
    Ok(Some(crate::kw::text("call", |dst| {
        crate::kw::k::web_modules_call(
            1,
            plan.str(row.extension).as_bytes(),
            plan.str(row.declared).as_bytes(),
            values.as_bytes(),
            cmd.as_bytes(),
            dst,
        )
    })))
}
