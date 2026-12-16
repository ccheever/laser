impl Configuration {
    fn for_plan(plan: &exact_plan::Plan) -> Self {
        use crate::selection;
        use exact_plan::EventKind::{Blur, Change, Focus, Hover, Key};
        let views = canvas_views::project(plan);
        let secure = crate::ffi::at_selection_secure_field_text(
            &views.nodes,
            &views.bindings,
            &views.derives,
            &plan.code,
            &views.spans,
            &views.text,
        )
        .unwrap();
        let providers = [
            selection::native(plan, "Image"),
            secure,
            selection::separator_keys(plan),
            super::images::plan_uses_image_load(plan),
            selection::accessibility_hidden(plan),
            selection::status_announcements(plan),
            prebuilt::authored_inert(plan),
            selection::prompt_fields(plan),
            selection::clock(plan),
        ]
        .map(u8::from);
        let tags = [Change, Key, Blur, Focus, Hover].map(|e| e as u8);
        let mask =
            crate::ffi::at_canvas_configuration(&views.nodes, &views.events, &providers, &tags)
                .unwrap();
        let b = |i: u32| mask & (1u32 << i) != 0;
        Self {
            images: b(0),
            field_events: b(1),
            secure_field: b(2),
            field_change: b(3),
            field_submit: b(4),
            field_keys: b(5),
            hover: b(6),
            accessibility_hidden: b(7),
            status_announcements: b(8),
            authored_inert: b(9),
            prompt_fields: b(10),
            seek_clock: b(11),
        }
    }

    fn bits(&self) -> u32 {
        [
            self.images,
            self.field_events,
            self.secure_field,
            self.field_change,
            self.field_submit,
            self.field_keys,
            self.hover,
            self.accessibility_hidden,
            self.status_announcements,
            self.authored_inert,
            self.prompt_fields,
            self.seek_clock,
        ]
        .iter()
        .enumerate()
        .map(|(i, &b)| (b as u32) << i)
        .sum()
    }
    fn rust_flags(self, kind: ResidentKind, development: bool) -> String {
        let bits = self.bits();
        let recipe = prebuilt::Recipe::new(kind).rust_flags(development);
        canvas_bytes(|dst| crate::ffi::at_canvas_flags(bits, recipe.as_bytes(), dst))
    }
}
