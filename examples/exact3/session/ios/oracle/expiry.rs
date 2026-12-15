fn timings() -> Vec<(u64,u64)> {
    // seeded_idle_device_is_deleted_on_the_next_pool_operation
    let mut pairs = vec![(3,IDLE_MS+3),(0,0),(0,u64::MAX),(3,2),(3,3),(1,600000),
                         (1,600002),(u64::MAX-600000,u64::MAX),(u64::MAX,0)];
    let mut seed = 457u64;
    for _ in 0..16 {
        seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let idle = seed>>1;
        pairs.push((idle,idle+seed%1200000));
    }
    pairs
}

fn main() {
    for (i,(idle,now)) in timings().into_iter().enumerate() {
        let result=Pool::expired(&Row{idle}, now);
        println!("pub fn test_ios_idle_{i}() -> bool:\n\treturn ios_expired(idle: {idle}, now: {now})=={result}");
    }
}
