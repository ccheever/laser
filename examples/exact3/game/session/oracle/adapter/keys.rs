use crate::{ffi, Session};
use exact_game_render_core::{PreparedKeys, ShaderKeys};

fn message(action: u32) -> String {
    let mut buf = [0; 128];
    let n = ffi::gs_key_message(action, &mut buf).unwrap() as usize;
    assert!(n > 0);
    String::from_utf8(buf[..n].to_vec()).unwrap()
}
impl<V: crate::ViewStorage> Session<V> {
    fn key_request(&self, op: u32) -> u32 {
        ffi::gs_key_request(op, self.renderer.is_some(), self.record_selections).unwrap()
    }
    pub fn shader_origin(&self, source: &str) -> Option<(&'static str, usize)> {
        match self.key_request(0) & 255 {
            0 => None,
            1 => self.renderer.as_ref().unwrap().shader_origin(source),
            _ => unreachable!(),
        }
    }
    pub fn record_shader_selections(&mut self) -> Result<(), String> {
        let effect = self.key_request(1);
        self.record_selections = effect >> 8 != 0;
        match effect & 255 {
            2 => Ok(()),
            err => Err(message(err)),
        }
    }
    pub fn prepare_shader_keys(&self, keys: ShaderKeys) -> Result<PreparedKeys, String> {
        match self.key_request(2) & 255 {
            3 => self.renderer.as_ref().unwrap().prepare_shader_keys(keys),
            err => Err(message(err)),
        }
    }
    pub fn commit_shader_keys(&mut self, prepared: PreparedKeys) {
        match self.key_request(3) & 255 {
            4 => self.renderer.as_mut().unwrap().commit_shader_keys(prepared),
            err => panic!("{}", message(err)),
        }
    }
}
