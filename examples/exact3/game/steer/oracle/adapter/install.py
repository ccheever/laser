dependent='exact-game-lantern-field'
p=src/'lib.rs'
t=p.read_text()
start=t.index('        motion::check_ge0("max_speed"')
t=t[:start]+'''        match port_ffi::st_limits_new(max_speed.to_bits(),turn_rate.to_bits(),hz).unwrap() {
            0=>{},1=>refusal::negative_scalar("max_speed",max_speed),
            2=>refusal::negative_scalar("turn_rate",turn_rate),
            _=>refusal::hz_zero(hz)
        }
'''+t[t.index('        Self {',start):]
p.write_text(body(t,'pub fn dt(','f32::from_bits(port_ffi::st_limits_dt(self.hz).unwrap())'))
