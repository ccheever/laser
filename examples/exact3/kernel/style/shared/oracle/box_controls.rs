use exact_kernel_style::{
    control::{default_control_size, ControlKind},
    style::metrics::{self, Column},
};
fn main() {
    let kinds = [
        ControlKind::Checkbox,
        ControlKind::Switch,
        ControlKind::Radio,
        ControlKind::File,
        ControlKind::Select,
        ControlKind::Range,
        ControlKind::Date,
        ControlKind::Time,
        ControlKind::DateTimeLocal,
        ControlKind::Button,
        ControlKind::Progress,
        ControlKind::ProgressBar,
    ];
    for (i, column) in [
        Column::Web,
        Column::Ios,
        Column::Mac,
        Column::Neutral,
        Column::Material,
        Column::Terminal,
    ]
    .into_iter()
    .enumerate()
    {
        metrics::set_column(column);
        assert_eq!(metrics::column(), column);
        for (j, em) in [0.0_f32, 13.25, 31.0].into_iter().enumerate() {
            print!("{i:02x}{j:02x}");
            for b in em.to_le_bytes() {
                print!("{b:02x}")
            }
            for kind in kinds {
                let (x, y) = default_control_size(kind, em);
                for b in x.to_le_bytes().into_iter().chain(y.to_le_bytes()) {
                    print!("{b:02x}")
                }
            }
            println!();
        }
    }
}
