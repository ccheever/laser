//! Run this example with the generated scroll_owner binding.
include!(env!("LASER_OWNER_RS"));
use host::{Error, Session};

/// A delayed measurement from the first session must leave the new row alone.
pub fn delayed_measurement() -> Result<u32, Error> {
    let mut ui = Session::new(1)?;
    ui.create(0)?;
    assert!(ui.open(0, 32)?);
    let late = ui.request(0)?;
    ui.restart();
    ui.create(0)?;
    assert!(ui.open(0, 91)?);
    let current = ui.request(0)?;
    assert_eq!(ui.redeem(0, &late, 999), Err(Error::WrongSession));
    assert_eq!(ui.height(0)?, 91);
    assert_eq!(ui.redeem(0, &current, 60)?, 1);
    ui.height(0)
}

#[cfg(test)]
mod tests;
