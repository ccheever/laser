// The host lends memory and translates opaque device ids to typed handles.
// No pointer, Rust layout or handle is exposed to a K consumer.
use crate::frame::{Plan, Writer};
use crate::rc_native as k;
use crate::renderer::Slot;
use exact_gpu_device::{BindGroup, Binding, BindingResource, Buffer, BufferUsage, Command, Handle, Kind};

fn token<T>(h: Handle<T>) -> u64 {
    u64::from(h.index) | (u64::from(h.generation) << 32)
}

fn handle<T>(id: u64) -> Handle<T> {
    Handle::new(id as u32, (id >> 32) as u32)
}

pub(crate) struct ZeroBase {
    pub(super) state: k::RcZeroBase,
    groups: Vec<k::RcZeroGroup>,
}

impl ZeroBase {
    pub(crate) fn for_target() -> Self {
        Self {
            state: k::rc_zero_new(cfg!(target_abi = "sim")).unwrap(),
            groups: Vec::new(),
        }
    }

    pub(crate) fn set_enabled(&mut self, enabled: bool) {
        k::rc_zero_enable(&mut self.state, enabled).unwrap();
    }

    pub(crate) fn find(&self, producer: usize, first: u32, end: u32) -> Option<Handle<BindGroup>> {
        let id = k::rc_zero_lookup(&self.state, &self.groups, producer.try_into().unwrap(), first, end).unwrap();
        (id != 0).then(|| handle(id))
    }
}

impl super::Gpu {
    pub(crate) fn prepare_zero_base(
        &mut self,
        w: &mut Writer,
        slots: &[Slot],
        planned: &[Vec<Plan>],
        now: usize,
    ) {
        let action = k::rc_zero_begin(&mut self.zero_base.state).unwrap();
        for row in &self.zero_base.groups[..action as u32 as usize] {
            w.destroy(Kind::BindGroup, handle::<BindGroup>(row.token));
        }
        if action >> 32 == 0 { return; }

        let mut spans = Vec::new();
        for plan in planned.iter().flatten() {
            for batch in &plan.batches {
                for &(start,end) in &batch.spans {
                    spans.extend([u32::try_from(plan.producer).unwrap(),start,end]);
                }
            }
        }
        let n = k::rc_zero_spans(&mut spans).unwrap() as usize;
        if n == 0 { return; }
        self.zero_base.groups.resize(n, k::RcZeroGroup::default());
        let mut data = Vec::new();
        for (key,row) in spans[..3*n].chunks_exact(3).zip(&mut self.zero_base.groups) {
            let src = slots[key[0] as usize].store.order.bytes(key[1],key[2]);
            let base = data.len();
            let offset = k::rc_zero_offset(base as u64).unwrap();
            data.resize(usize::try_from(offset).unwrap().checked_add(src.len()).unwrap(), 0);
            assert!(k::rc_zero_pack(row,key[0],key[1],key[2],base as u64,offset,src,&mut data[base..]).unwrap());
        }
        let want = k::rc_zero_capacity(data.len() as u64).unwrap();
        match k::rc_zero_storage(&self.zero_base.state, want).unwrap() {
            0 => {}
            action @ (1 | 2) => {
                if action == 2 {
                    w.destroy(Kind::Buffer, handle::<Buffer>(self.zero_base.state.scratch));
                }
                let buffer = self.buffer(w, want, BufferUsage::STORAGE);
                assert!(k::rc_zero_install(&mut self.zero_base.state,want,token(buffer)).unwrap());
            }
            _ => panic!("unrepresentable scratch buffer"),
        }
        w.write(handle(self.zero_base.state.scratch), 0, &data);
        let base = self.base.as_ref().expect("prepared");
        let layout = base.layout;
        let pose = base.pose.expect("prepared");
        let mut inputs = k::RcZeroInputs {
            globals: token(base.globals), globals_bytes: self.globals_bytes,
            pose0: token(pose[0]), pose1: token(pose[1]),
            first: base.capacity.0, second: base.capacity.1, ..Default::default()
        };
        for index in 0..n {
            let group = self.handle();
            let row = &mut self.zero_base.groups[index];
            let (records,count) = self.made[row.producer as usize].buffers[0].expect("prepared");
            inputs.records = token(records);
            inputs.record_count = count;
            let mut bindings = [k::RcZeroBinding::default(); 5];
            assert!(k::rc_zero_publish(&mut self.zero_base.state,row,token(group),&inputs,
                now.try_into().unwrap(),&mut bindings).unwrap());
            let entries = bindings.into_iter().enumerate().map(|(i,b)| Binding {
                binding: i as u32,
                resource: BindingResource::Buffer(handle(b.buffer),b.offset,b.size),
            }).collect();
            w.push(Command::CreateBindGroup(group,layout,entries));
        }
    }
}
