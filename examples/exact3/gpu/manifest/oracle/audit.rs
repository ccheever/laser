use super::*;

pub fn imports(vk: &BakedVulkanShader) {
    for next in [0x10000, 0x10100] {
        for count in [5, 6] {
            let mut v = vk.clone();
            let mut module = vec![
                0x07230203,
                0x10300,
                0,
                1,
                0,
                (count << 16) | 11,
                1,
                0x4c534c47,
                0x6474732e,
                0x3035342e,
            ];
            if count == 6 {
                module.push(0);
            }
            module.extend([next, 0x4000f, 0, 7, 0x7376]);
            v.modules[0] = module;
            v.manifest_sha256 = v.digest();
            let case = if count == 5 {
                "unterminated-import"
            } else {
                "terminated-import"
            };
            emit(15, 0, &pack(&v), case);
            let bundle = pack(&vec![v]);
            emit(26, 0, &bundle, case);
            let file = [
                b"EXVKMNF1".as_slice(),
                &pack(&VULKAN_SHADER_ABI.to_string()),
                &bundle,
            ]
            .concat();
            emit(27, 0, &file, case);
        }
    }
}
