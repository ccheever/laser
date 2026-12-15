mod k {
    include!(env!("K_ABI"));
}
use exact_linux::Host;
use panel_monitor::{flipper::PANEL, History, Machine, PLAN};
use std::{cell::RefCell, rc::Rc};
fn main() -> Result<(), String> {
    let history = Rc::new(RefCell::new(History::default()));
    let mut plan = None;
    let mut host: Option<Host<Machine>> = None;
    let mut file = None;
    let mut ppm = None;
    let mut step = 0;
    loop {
        let mut arg = String::new();
        if step == 4 {
            let mut args = std::env::args().skip(1);
            arg = args.next().unwrap_or_default();
            file = args.next();
        }
        step = k::panel_main(
            step,
            true,
            arg.as_bytes(),
            file.is_some(),
            cfg!(target_os = "linux"),
        )
        .unwrap();
        match step {
            0 => return Ok(()),
            1 => {
                plan = Some(
                    exact_plan::Plan::decode(PLAN)
                        .map_err(|e| format!("panel.plan does not decode: {e:?}"))?,
                )
            }
            2 => {
                host = Some(Host::boot(
                    plan.take().unwrap(),
                    "/",
                    Machine {
                        root: "/".into(),
                        history: history.clone(),
                    },
                    (),
                    PANEL,
                )?)
            }
            3 => {
                let h = history.clone();
                host.as_mut()
                    .unwrap()
                    .pictures_with(Box::new(move |s| h.borrow_mut().picture(s)))
            }
            4 => (),
            5 => ppm = Some(host.as_mut().unwrap().frame()?.ppm()),
            6 => {
                let path = file.as_ref().unwrap();
                std::fs::write(path, ppm.take().unwrap()).map_err(|e| format!("{path}: {e}"))?
            }
            #[cfg(target_os = "linux")]
            7 => panel_monitor::flipper::on_the_panel(host.as_mut().unwrap()),
            #[cfg(target_os = "linux")]
            8 => exact_linux::wayland::run(host.as_mut().unwrap(), "panel-monitor")?,
            9 => return Err("--frame needs the file to write".into()),
            10 => {
                return Err(
                    "a display needs Linux and Wayland; on this machine use --frame FILE".into(),
                )
            }
            _ => unreachable!(),
        }
    }
}
