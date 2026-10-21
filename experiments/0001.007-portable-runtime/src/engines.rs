use crate::{bytecode::Program, capability, KINDS};
use rquickjs::{Context, Function, Runtime};
use std::{cell::Cell, fs, rc::Rc, time::Instant};
use wasmi::{Caller, Engine, Instance, Linker, Memory, Module, Store};

pub enum Arm {
    Native {state:[i32;64], version:i32, calls:u64},
    Bytecode {state:[i32;64], programs:Vec<Program>, calls:u64},
    Wasm {store:Store<u64>, instance:Instance, memory:Memory, state_offset:usize},
    Js { _runtime: Runtime, context:Context, calls:Rc<Cell<u64>> },
}

impl Arm {
    pub fn prepare(name:&str, version:i32, engine:&Engine) -> (Self,u128,u128) {
        Self::try_prepare(name,version,engine).unwrap()
    }
    pub fn try_prepare(name:&str, version:i32, engine:&Engine) -> Result<(Self,u128,u128),String> {
        let start=Instant::now();
        let base=if version==99 {"generated/adversarial"} else {"generated"};
        match name {
            "native" => Ok((Self::Native {state:[0;64],version,calls:0},0,0)),
            "bytecode" => {
                let programs = KINDS.iter().map(|k| {
                    let bytes=fs::read(format!("{base}/{k}-v{version}.fbc")).map_err(|e|e.to_string())?;
                    Program::parse(&bytes)
                }).collect::<Result<Vec<_>,String>>()?;
                let validation=start.elapsed().as_nanos();
                Ok((Self::Bytecode {state:[0;64],programs,calls:0},validation,0))
            },
            "wasmi" | "wasmi-clang" => {
                let suffix=if name=="wasmi-clang" {"-clang"} else {""};
                let bytes=fs::read(format!("{base}/v{version}{suffix}.wasm")).map_err(|e|e.to_string())?;
                let module=Module::new(engine,bytes.as_slice()).map_err(|e|e.to_string())?;
                let validation=start.elapsed().as_nanos();
                let instantiate=Instant::now();
                let mut store=Store::new(engine,0u64);
                let mut linker=Linker::new(engine);
                linker.func_wrap("host","cap", |mut caller:Caller<'_,u64>,a:i32,b:i32| {
                    *caller.data_mut() += 1; capability(a,b)
                }).map_err(|e|e.to_string())?;
                let instance=linker.instantiate(&mut store,&module).map_err(|e|e.to_string())?
                    .start(&mut store).map_err(|e|e.to_string())?;
                let memory=instance.get_memory(&store,"memory").ok_or("missing memory")?;
                let state_offset=if name=="wasmi-clang" {
                    instance.get_typed_func::<(),i32>(&store,"state_ptr").map_err(|e|e.to_string())?
                        .call(&mut store,()).map_err(|e|e.to_string())? as usize
                } else {0};
                if state_offset.checked_add(256).ok_or("state offset overflow")?>memory.data(&store).len() {
                    return Err("state bounds".into());
                }
                for kind in KINDS { instance.get_typed_func::<(i32,i32),i32>(&store,kind).map_err(|e|e.to_string())?; }
                Ok((Self::Wasm {store,instance,memory,state_offset},validation,instantiate.elapsed().as_nanos()))
            },
            "quickjs" => {
                let runtime=Runtime::new().map_err(|e|e.to_string())?;
                runtime.set_memory_limit(16*1024*1024);
                let context=Context::full(&runtime).map_err(|e|e.to_string())?;
                let calls=Rc::new(Cell::new(0u64));
                let counter=calls.clone();
                context.with(|ctx| -> rquickjs::Result<()> {
                    let host=Function::new(ctx.clone(),move |a:i32,b:i32| {
                        counter.set(counter.get()+1); capability(a,b)
                    })?;
                    ctx.globals().set("host",host)
                }).map_err(|e|e.to_string())?;
                let instantiate=start.elapsed().as_nanos();
                let load=Instant::now();
                let source=fs::read(format!("{base}/v{version}.js")).map_err(|e|e.to_string())?;
                context.with(|ctx| ctx.eval::<(),_>(source)).map_err(|e|e.to_string())?;
                Ok((Self::Js {_runtime:runtime,context,calls},load.elapsed().as_nanos(),instantiate))
            },
            _ => Err("unknown arm".into()),
        }
    }
    pub fn reset(&mut self) {
        if let Self::Js {context,..}=self {
            context.with(|ctx| ctx.globals().get::<_,Function>("clearState").unwrap().call::<_,()>(()).unwrap());
        } else {self.set_state(&[0;64]);}
        self.clear_calls();
    }
    pub fn clear_calls(&mut self) {
        match self {
            Self::Native {calls,..}| Self::Bytecode {calls,..} => *calls=0,
            Self::Wasm {store,..} => *store.data_mut()=0,
            Self::Js {calls,..} => calls.set(0),
        }
    }
    pub fn calls(&self)->u64 {
        match self {
            Self::Native {calls,..}|Self::Bytecode {calls,..} => *calls,
            Self::Wasm {store,..} => *store.data(),
            Self::Js {calls,..} => calls.get(),
        }
    }
    pub fn set_state(&mut self,state:&[i32;64]) {
        match self {
            Self::Native {state:s,..}|Self::Bytecode {state:s,..} => *s=*state,
            Self::Wasm {memory,store,state_offset,..} => {
                let bytes:Vec<u8>=state.iter().flat_map(|x|x.to_le_bytes()).collect();
                memory.write(store,*state_offset,&bytes).unwrap();
            },
            Self::Js {context,..} => context.with(|ctx| {
                ctx.globals().get::<_,Function>("replaceState").unwrap().call::<_,()>((state.to_vec(),)).unwrap();
            }),
        }
    }
    pub fn state(&self)->[i32;64] {
        match self {
            Self::Native {state,..}|Self::Bytecode {state,..} => *state,
            Self::Wasm {memory,store,state_offset,..} => {
                let bytes=&memory.data(store)[*state_offset..*state_offset+256];
                std::array::from_fn(|i|i32::from_le_bytes(bytes[4*i..4*i+4].try_into().unwrap()))
            },
            Self::Js {context,..} => context.with(|ctx| {
                let vec=ctx.eval::<Vec<i32>,_>("state").unwrap(); vec.try_into().unwrap()
            }),
        }
    }
    pub fn run(&mut self,kind:usize,seed:i32,n:i32)->i32 {
        match self {
            Self::Native {state,version,calls} => native(kind,seed,n,*version,state,calls),
            Self::Bytecode {programs,state,calls} => programs[kind].run(seed,n,state,calls).unwrap(),
            Self::Wasm {store,instance,..} => instance.get_typed_func::<(i32,i32),i32>(&*store,KINDS[kind]).unwrap().call(store,(seed,n)).unwrap(),
            Self::Js {context,..} => context.with(|ctx| {
                ctx.globals().get::<_,Function>("run").unwrap().call::<_,i32>((KINDS[kind],seed,n)).unwrap()
            }),
        }
    }
    pub fn traps(&mut self) {
        match self {
            Self::Wasm {store,instance,..} => {
                for name in ["add","mul"] {
                    let f=instance.get_typed_func::<(i32,i32),i32>(&*store,name).unwrap();
                    assert!(f.call(&mut *store,(i32::MAX,2)).is_err());
                }
                let f=instance.get_typed_func::<(),i32>(&*store,"oob").unwrap();
                assert!(f.call(&mut *store,()).is_err());
            },
            Self::Js {context,..} => context.with(|ctx| {
                for s in ["add(2147483647,2)","mul(2147483647,2)","read(64)"] {
                    assert!(ctx.eval::<i32,_>(s).is_err());
                    ctx.catch();
                }
            }),
            Self::Native {..} => {
                assert!(i32::MAX.checked_add(2).is_none());
                assert!(i32::MAX.checked_mul(2).is_none());
                assert!([0i32;64].get(64).is_none());
            },
            Self::Bytecode {programs,..} => assert_eq!(programs[0].version,1),
        }
    }
}

#[inline(never)]
fn native(kind:usize,seed:i32,n:i32,version:i32,state:&mut [i32;64],calls:&mut u64)->i32 {
    let mut x=std::hint::black_box(seed)&65535;
    let mut acc=0i32;
    for i in 0..std::hint::black_box(n) {
        x=(x.checked_mul(33).unwrap()^i)&65535;
        x=x.checked_add(if x&1!=0 {17} else {3}).unwrap()&65535;
        let mut value=x;
        if kind==1 {
            let index=(i&63) as usize;
            value=state[index].checked_add(x).unwrap().checked_add(version).unwrap()&65535;
            state[index]=value;
            value=capability(value,1); *calls+=1;
        } else if kind==2 { value=capability(x,1); *calls+=1; }
        acc=acc.checked_add(value).unwrap()&1073741823;
    }
    if kind==3 { *calls+=1; acc=capability(acc,n); }
    std::hint::black_box(acc)
}
