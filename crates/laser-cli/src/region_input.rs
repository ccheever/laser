//! @ref LLP 0049.004#revision — use exactly the same listing and
//! region digest for queries and linked replay. No normal build path.
use laser_ir::IrModule;
use laser_pilot::region::Region;

pub(crate) const PLACE: &str = "--place-arm64=";

pub(crate) fn read<'a>(module: &'a IrModule, arg: &str) -> Result<(Region<'a>, String), String> {
    if let Some(s) = arg.strip_prefix(PLACE) {
        return Region::place_locals(module, s);
    }
    let code = std::fs::read_to_string(arg).map_err(|e| format!("{arg}: {e}"))?;
    Ok((Region::parse(module, &code)?, code))
}
