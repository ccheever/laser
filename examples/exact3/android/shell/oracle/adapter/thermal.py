"""Thermal host operations. The extra Darwin fixture uses the original NDK test doubles."""
from pathlib import Path

def patch(src,replace):
    path=src/'android/thermal.rs'
    data=replace(path.read_text(),'        for _ in 0..4 {','    fn main(&self)', '''        let mut attempt=0;
        let mut request=ash::ash_thermal(0,attempt,main.is_closed(),0,false,false,false).unwrap();
        let mut revision=0;
        let mut status=0;
        loop {
            match request {
                0=>return Ok(()),
                1=>{
                    revision=main.thermal_reading().0;
                    status=unsafe{AThermal_getCurrentThermalStatus(self.manager.as_ptr())};
                    request=ash::ash_thermal(1,attempt,false,status,false,false,false).unwrap();
                }
                2=>{
                    let reading=main.thermal_reading();
                    let changed=reading.0!=revision;
                    request=ash::ash_thermal(2,attempt,false,status,changed,!changed && supplied(reading),false).unwrap();
                }
                3=>{
                    let (wall,input)=clock.stamps();
                    let post=main.initial_thermal(revision,status,wall,input);
                    request=ash::ash_thermal(3,attempt,false,status,post.is_none(),false,post==Some(true)).unwrap();
                }
                4=>return Err(format!("Read the initial Android thermal status: {status}")),
                5=>return Err("Publish the initial Android thermal status. Reopen the Activity.".into()),
                6=>return Err("The initial Android thermal status kept changing. Reopen the Activity.".into()),
                7=>{
                    attempt+=1;
                    request=ash::ash_thermal(0,attempt,main.is_closed(),0,false,false,false).unwrap();
                }
                _=>unreachable!()
            }
        }
    }

''')
    data=data.replace('fn unregister(&self) -> Result<(), i32> {','fn unregister_code(&self) -> i32 {')
    data=replace(data,'        match code {','impl Drop for Registration', '''        code
    }

    #[cfg(test)]
    fn unregister(&self) -> Result<(),i32> {
        let code=self.unregister_code();
        match ash::ash_unregister(&mut [0;2],code,libc::EINVAL).unwrap() {
            0=>Ok(()), _=>Err(code)
        }
    }
}

''')
    data=replace(data,'        let backoff_cap =','unsafe extern "C" fn notice', '''        let mut q=[0;2];
        loop {
            let code=self.unregister_code();
            match ash::ash_unregister(&mut q,code,libc::EINVAL).unwrap() {
                0=>{
                    unsafe {drop(Box::from_raw(self.context));AThermal_releaseManager(self.manager.as_ptr());}
                    return
                }
                1=>{
                    let (main,_)=unsafe{&*self.context};
                    if let Some(main)=main.upgrade(){
                        MainHandle(main).diagnostic(Diagnostic::ThermalUnregister(code));
                    }
                }
                2=>{},
                _=>unreachable!()
            }
            thread::sleep(Duration::from_millis(q[1].into()));
        }
    }
}

''')
    from . import worker
    data=worker.patch(data,replace)
    errors=[
        ('"Acquire the Android thermal service.".into()',0,'0'),
        ('format!("Register the Android thermal listener: {code}")',1,'code'),
        ('format!("Read the initial Android thermal status: {status}")',2,'status'),
        ('"Publish the initial Android thermal status. Reopen the Activity.".into()',3,'0'),
        ('"The initial Android thermal status kept changing. Reopen the Activity.".into()',4,'0'),
        ('"The Android frame thread ended before startup. Reopen the Activity.".into()',5,'0'),
    ]
    for expr,kind,status in errors:
        assert data.count(expr)==1,expr
        data=data.replace(expr,f'thermal_error({kind},{status})')
    data=replace(data, '    if let Some(main) = main.upgrade() {', 'impl Thermal {', """    let mut live=None;
    let mut stamps=None;
    let mut request=ash::ash_notice(0,false).unwrap();
    loop {
        match request {
            0=>return,
            1=>live=main.upgrade(),
            2=>stamps=Some(clock.stamps()),
            3=>{
                let (wall,input)=stamps.take().unwrap();
                MainHandle(live.take().unwrap()).background_lifecycle(Lifecycle::Thermal(status),wall,input);
            },
            _=>unreachable!()
        }
        request=ash::ash_notice(request,live.is_some()).unwrap();
    }
}

fn thermal_error(kind:u32,code:i32)->String {
    let mut bytes=[0;96];
    let n=ash::ash_thermal_error(kind,code,&mut bytes).unwrap();
    String::from_utf8(bytes[..n as usize].to_vec()).unwrap()
}

""")
    path.write_text(data)

def darwin_fixture(src):
    # Only the extra test invocation enables these modules. The standard
    # suite keeps the exact platform configuration of the reference.
    for name in ['lib.rs','android/thermal.rs','crossing.rs']:
        path=src/name
        data=path.read_text().replace('all(test, target_os = "linux")','all(test, any(target_os = "linux", target_os = "macos"))')
        if name=='crossing.rs':
            data+='''
#[cfg(all(test,target_os="macos"))]
pub(crate) enum Diagnostic { ThermalUnregister(i32) }
#[cfg(all(test,target_os="macos"))]
impl<W:Send+'static> MainHandle<W>{
    pub(crate) fn diagnostic(&self,Diagnostic::ThermalUnregister(code):Diagnostic){
        let mut buf=[0;80];
        let n=ash::ash_message(true,code as u64,&mut buf).unwrap() as usize;
        eprint!("{}",std::str::from_utf8(&buf[..n]).unwrap());
    }
}
'''
        path.write_text(data)
    path=src/'clock.rs'
    data=path.read_text()
    data=data.replace('#[cfg(any(target_os = "android", target_os = "linux"))]\nfn stamp_ns', '#[cfg(any(test, target_os = "android", target_os = "linux"))]\nfn stamp_ns')
    i=data.index('#[cfg(any(target_os = "android", target_os = "linux"))]\nimpl LaunchClock')
    data=data[:i]+'''
#[cfg(all(test,target_os="macos"))]
#[allow(unsafe_code)]
fn sample(launch:bool,step:u32)->u64{
    let id=match ash::ash_clock_request(launch,step).unwrap(){
        1=>libc::CLOCK_REALTIME,2=>libc::CLOCK_MONOTONIC,3=>libc::CLOCK_UPTIME_RAW,_=>unreachable!()
    };
    let mut ts=libc::timespec{tv_sec:0,tv_nsec:0};
    assert_eq!(unsafe{libc::clock_gettime(id,&mut ts)},0);
    stamp_ns(ts.tv_sec as u64,ts.tv_nsec as u64)
}
#[cfg(all(test,target_os="macos"))]
fn boottime_ns()->u64 {sample(false,0)}
#[cfg(all(test,target_os="macos"))]
fn monotonic_ns()->u64 {sample(false,1)}
'''+data[i:].replace('any(target_os = "android", target_os = "linux")','any(target_os = "android", target_os = "linux", all(test,target_os="macos"))')
    path.write_text(data)
