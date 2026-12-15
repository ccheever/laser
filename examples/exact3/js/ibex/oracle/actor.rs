use super::*;
use std::io::Write;

#[test]
fn timer_traces() {
    let mut f = std::fs::File::create(std::env::var("IBX_ACTOR").unwrap()).unwrap();
    for (m, mode) in [
        ExecutionMode::StatefulActor,
        ExecutionMode::DrivenVerify,
        ExecutionMode::StatelessCall,
        ExecutionMode::BuildBake,
    ]
    .into_iter()
    .enumerate()
    {
        let mut a = IbexActorRuntime::new(EngineConfig::default(), 5, mode, []).unwrap();
        writeln!(
            f,
            "@export_abi
pub fn test_ibx_timer_{m}() -> bool:
	facets no_gc, fuel
	var state: FixedArray[u64, 6]=fixed_new()
	var slots: FixedArray[u64, 30]=fixed_new()
	var due: FixedArray[u64, 40]=fixed_new()
	if ibx_open_actor(edit state: state.as_mut_slice(), mode: {m}, epoch: 5)!={}: return false
	if ibx_actor_meta(state: state.as_slice(), field: 5)!=5 or ibx_actor_meta(state: state.as_slice(), field: 3)!={m}: return false
	if ibx_actor_result(state: state.as_slice(), draws: 1)!={}: return false
	if not ibx_actor_result(state: state.as_slice(), draws: 0): return false
	state[1]=1
	state[3]={m}
	state[5]=5
	if ibx_can_turn(state: state.as_slice(), epoch: 4)!=2: return false
	if ibx_can_turn(state: state.as_slice(), epoch: 5)!=0: return false", (m%2==1) as u32,m!=3
        )
        .unwrap();
        let mut step = 0;
        for (delay, period) in [
            (50, None),
            (25, Some(25)),
            (30, None),
            (30, Some(0)),
            (-1, Some(-1)),
            (i64::MAX, None),
        ] {
            let n = step;
            step += 1;
            let r = a.schedule_timer(delay, period, "timer");
            writeln!(f,"\tlet s{n}=ibx_schedule(edit state: state.as_mut_slice(), edit slots: slots.as_mut_slice(), delay: {delay}, period: {}, repeats: {})",period.unwrap_or_default(),period.is_some()).unwrap();
            match r {
                Ok(id) => writeln!(f, "\tif slots[3*s{n}]!={id}: return false").unwrap(),
                Err(RuntimeFault::ForbiddenGlobal { .. }) => {
                    writeln!(f, "\tif s{n}!=4294967293: return false").unwrap()
                }
                _ => panic!(),
            }
            if n == 1 || n == 5 {
                for delta in if n == 1 {
                    vec![30, 30]
                } else {
                    vec![-1, 30, 1, i64::MAX, 1]
                } {
                    let due = a.advance_clock_ms(delta);
                    writeln!(f,"\tif ibx_advance(edit state: state.as_mut_slice(), edit slots: slots.as_mut_slice(), delta: {delta}, edit due: due.as_mut_slice())!={}: return false",due.len()).unwrap();
                    for (i, t) in due.iter().enumerate() {
                        writeln!(
                            f,
                            "\tif due[{}]!={} or due[{}]!={} or due[{}]!={}: return false",
                            4 * i + 1,
                            t.id,
                            4 * i + 2,
                            t.fire_at_ms,
                            4 * i + 3,
                            t.repeat_ms.unwrap_or(0)
                        )
                        .unwrap();
                    }
                    if n == 1 {
                        writeln!(f,"\tif (ibx_cancel(edit state: state.as_mut_slice(), edit slots: slots.as_mut_slice(), id: 1)!=4294967295)!={}: return false",a.cancel_timer(1)).unwrap();
                    }
                    writeln!(
                        f,
                        "\tif state[0]!={} or state[2]!={}: return false",
                        a.now_ms,
                        a.timers.len()
                    )
                    .unwrap();
                }
            }
        }
        let cancelled = a.begin_shutdown();
        assert!(matches!(
            a.schedule_timer(0, None, "late"),
            Err(RuntimeFault::EngineRetired { .. })
        ));
        writeln!(f,"\tif ibx_shutdown(edit state: state.as_mut_slice(), edit slots: slots.as_mut_slice())!={cancelled}: return false
	if ibx_schedule(edit state: state.as_mut_slice(), edit slots: slots.as_mut_slice(), delay: 0, period: 0, repeats: false)!=4294967294: return false
	if not ibx_actor_closed(edit state: state.as_mut_slice()): return false
	return state[4]==2 and state[2]==0 and ibx_can_turn(state: state.as_slice(), epoch: 5)==1").unwrap();
    }
}
