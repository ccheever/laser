mod k {
    include!(env!("K_ABI"));
}
use exact_linux::Host;
use panel_monitor::{flipper::PANEL, History, Machine, PLAN};
use std::{cell::RefCell, rc::Rc};

fn text(step: u32, path: &str, detail: &str) -> String {
    let mut buf = vec![0; 64 + path.len() + detail.len()];
    let n = k::panel_main_text(step, path.as_bytes(), detail.as_bytes(), &mut buf).unwrap();
    buf.truncate(n as usize);
    String::from_utf8(buf).unwrap()
}

fn main() -> Result<(), String> {
    let history = Rc::new(RefCell::new(History::default()));
    let mut plan = None;
    let mut host: Option<Host<Machine>> = None;
    let mut file = None;
    let mut ppm = None;
    let mut step = 0;
    let mut failure: Option<String> = None;
    let mut arg = String::new();
    let linux = cfg!(target_os = "linux");
    loop {
        if step == 4 {
            let mut args = std::env::args().skip(1);
            arg = args.next().unwrap_or_default();
            if k::panel_main(step, true, arg.as_bytes(), false, linux).unwrap() == 9 {
                file = args.next();
            }
        }
        let previous = step;
        step = k::panel_main(
            step,
            failure.is_none(),
            arg.as_bytes(),
            file.is_some(),
            linux,
        )
        .unwrap();
        failure = match step {
            0 => return Ok(()),
            1 => exact_plan::Plan::decode(PLAN)
                .map(|p| plan = Some(p))
                .err()
                .map(|e| format!("{e:?}")),
            2 => {
                let route = text(step + 10, "", "");
                Host::boot(
                    plan.take().unwrap(),
                    &route,
                    Machine {
                        root: route.clone().into(),
                        history: history.clone(),
                    },
                    (),
                    PANEL,
                )
                .map(|h| host = Some(h))
                .err()
            }
            3 => {
                let h = history.clone();
                host.as_mut()
                    .unwrap()
                    .pictures_with(Box::new(move |s| h.borrow_mut().picture(s)));
                None
            }
            4 => None,
            5 => host
                .as_mut()
                .unwrap()
                .frame()
                .map(|f| ppm = Some(f.ppm()))
                .err(),
            6 => std::fs::write(file.as_ref().unwrap(), ppm.take().unwrap())
                .err()
                .map(|e| e.to_string()),
            #[cfg(target_os = "linux")]
            7 => {
                panel_monitor::flipper::on_the_panel(host.as_mut().unwrap());
                None
            }
            #[cfg(target_os = "linux")]
            8 => exact_linux::wayland::run(host.as_mut().unwrap(), &text(step + 10, "", "")).err(),
            9 | 10 => {
                let mut msg = [0; 96];
                let len = k::panel_cli_error(step, &mut msg).unwrap();
                return Err(String::from_utf8(msg[..len as usize].to_vec()).unwrap());
            }
            11 => {
                return Err(text(
                    previous,
                    file.as_deref().unwrap_or(""),
                    &failure.unwrap(),
                ))
            }
            _ => unreachable!(),
        }
    }
}
