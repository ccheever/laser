use contract_syntax::*;

#[derive(Default)]
pub struct Store {
    pub bytes: Vec<u8>,
    pub edges: Vec<u32>,
    pub rows: Vec<u32>,
    pub cells: Vec<u64>,
}
impl Store {
    fn add(&mut self, kind: u32, tag: u32, first: usize, count: usize) -> u64 {
        let id = self.rows.len() / 4;
        self.rows.extend([
            kind,
            tag,
            first.try_into().unwrap(),
            count.try_into().unwrap(),
        ]);
        id as u64
    }
    fn row(&mut self, kind: u32, tag: u32, fields: &[u64]) -> u64 {
        let id = self.add(kind, tag, self.cells.len(), fields.len());
        self.cells.extend(fields);
        id
    }
    pub fn list<T: Pack>(&mut self, items: &[T]) -> u32 {
        let ids: Vec<u32> = items
            .iter()
            .map(|v| v.pack(self).try_into().unwrap())
            .collect();
        let id = self.add(0, 2, self.edges.len(), ids.len());
        self.edges.extend(ids);
        id as u32
    }
    fn bytes(&mut self, tag: u32, b: &[u8]) -> u64 {
        let id = self.add(0, tag, self.bytes.len(), b.len());
        self.bytes.extend(b);
        id
    }
}

pub trait Pack {
    fn pack(&self, store: &mut Store) -> u64;
    fn present(&self, store: &mut Store) -> u64 {
        self.pack(store)
    }
}
macro_rules! primitive {
    ($ty:ty,$conv:expr) => {
        impl Pack for $ty {
            fn pack(&self, _: &mut Store) -> u64 {
                ($conv)(*self)
            }
            fn present(&self, s: &mut Store) -> u64 {
                let bits = self.pack(s);
                s.row(0, 4, &[bits])
            }
        }
    };
}
primitive!(u16, u64::from);
primitive!(u32, u64::from);
primitive!(bool, u64::from);
primitive!(i32, |v: i32| v as u32 as u64);
primitive!(f64, f64::to_bits);

impl Pack for String {
    fn pack(&self, s: &mut Store) -> u64 {
        s.bytes(0, self.as_bytes())
    }
}
impl Pack for Vec<u8> {
    fn pack(&self, s: &mut Store) -> u64 {
        s.bytes(1, self)
    }
}
impl<T: Pack> Pack for Vec<T> {
    fn pack(&self, s: &mut Store) -> u64 {
        s.list(self) as u64
    }
}
impl<T: Pack> Pack for Option<T> {
    fn pack(&self, s: &mut Store) -> u64 {
        self.as_ref().map_or(u32::MAX as u64, |v| v.present(s))
    }
}
impl<A: Pack, B: Pack> Pack for (A, B) {
    fn pack(&self, s: &mut Store) -> u64 {
        let fields = [self.0.pack(s), self.1.pack(s)];
        s.row(0, 3, &fields)
    }
}
impl Pack for Span {
    fn pack(&self, s: &mut Store) -> u64 {
        s.row(
            2,
            0,
            &[
                self.line.into(),
                self.col.into(),
                self.end_col.into(),
                self.source_id.into(),
                0,
            ],
        )
    }
}
impl<T: Pack> Pack for Box<T> {
    fn pack(&self, s: &mut Store) -> u64 {
        (**self).pack(s)
    }
}
impl Pack for std::num::NonZeroU32 {
    fn pack(&self, _: &mut Store) -> u64 {
        self.get() as u64
    }
}
impl Pack for IdCarrier {
    fn pack(&self, s: &mut Store) -> u64 {
        match self {
            IdCarrier::String => {
                let cells = [];
                s.row(36, 0, &cells)
            }
            IdCarrier::Number => {
                let cells = [];
                s.row(36, 1, &cells)
            }
        }
    }
}
impl Pack for TypeExpr {
    fn pack(&self, s: &mut Store) -> u64 {
        match self {
            TypeExpr::Enum(arg0, arg1) => {
                let cells = [arg0.pack(s), arg1.pack(s)];
                s.row(38, 0, &cells)
            }
            TypeExpr::Id(arg0, arg1, arg2) => {
                let cells = [arg0.pack(s), arg1.pack(s), arg2.pack(s)];
                s.row(38, 1, &cells)
            }
            TypeExpr::Named(arg0, arg1) => {
                let cells = [arg0.pack(s), arg1.pack(s)];
                s.row(38, 2, &cells)
            }
            TypeExpr::Option(arg0, arg1) => {
                let cells = [arg0.pack(s), arg1.pack(s)];
                s.row(38, 3, &cells)
            }
            TypeExpr::List(arg0, arg1) => {
                let cells = [arg0.pack(s), arg1.pack(s)];
                s.row(38, 4, &cells)
            }
            TypeExpr::BoundedList(arg0, arg1, arg2) => {
                let cells = [arg0.pack(s), arg1.pack(s), arg2.pack(s)];
                s.row(38, 5, &cells)
            }
            TypeExpr::Action(arg0, arg1) => {
                let cells = [arg0.pack(s), arg1.pack(s)];
                s.row(38, 6, &cells)
            }
            TypeExpr::Infer(arg0) => {
                let cells = [arg0.pack(s)];
                s.row(38, 7, &cells)
            }
        }
    }
}
impl Pack for BinOp {
    fn pack(&self, s: &mut Store) -> u64 {
        match self {
            BinOp::Add => {
                let cells = [];
                s.row(56, 0, &cells)
            }
            BinOp::Sub => {
                let cells = [];
                s.row(56, 1, &cells)
            }
            BinOp::Mul => {
                let cells = [];
                s.row(56, 2, &cells)
            }
            BinOp::Div => {
                let cells = [];
                s.row(56, 3, &cells)
            }
            BinOp::Rem => {
                let cells = [];
                s.row(56, 4, &cells)
            }
            BinOp::Eq => {
                let cells = [];
                s.row(56, 5, &cells)
            }
            BinOp::Ne => {
                let cells = [];
                s.row(56, 6, &cells)
            }
            BinOp::Lt => {
                let cells = [];
                s.row(56, 7, &cells)
            }
            BinOp::Le => {
                let cells = [];
                s.row(56, 8, &cells)
            }
            BinOp::Gt => {
                let cells = [];
                s.row(56, 9, &cells)
            }
            BinOp::Ge => {
                let cells = [];
                s.row(56, 10, &cells)
            }
            BinOp::And => {
                let cells = [];
                s.row(56, 11, &cells)
            }
            BinOp::Or => {
                let cells = [];
                s.row(56, 12, &cells)
            }
        }
    }
}
impl Pack for UnOp {
    fn pack(&self, s: &mut Store) -> u64 {
        match self {
            UnOp::Neg => {
                let cells = [];
                s.row(57, 0, &cells)
            }
            UnOp::Not => {
                let cells = [];
                s.row(57, 1, &cells)
            }
        }
    }
}
impl Pack for Expr {
    fn pack(&self, s: &mut Store) -> u64 {
        match self {
            Expr::Number(arg0, arg1) => {
                let cells = [arg0.pack(s), arg1.pack(s)];
                s.row(58, 0, &cells)
            }
            Expr::Str(arg0, arg1) => {
                let cells = [arg0.pack(s), arg1.pack(s)];
                s.row(58, 1, &cells)
            }
            Expr::Template(arg0, arg1) => {
                let cells = [arg0.pack(s), arg1.pack(s)];
                s.row(58, 2, &cells)
            }
            Expr::Bool(arg0, arg1) => {
                let cells = [arg0.pack(s), arg1.pack(s)];
                s.row(58, 3, &cells)
            }
            Expr::None(arg0) => {
                let cells = [arg0.pack(s)];
                s.row(58, 4, &cells)
            }
            Expr::List(arg0, arg1) => {
                let cells = [arg0.pack(s), arg1.pack(s)];
                s.row(58, 5, &cells)
            }
            Expr::Some(arg0, arg1) => {
                let cells = [arg0.pack(s), arg1.pack(s)];
                s.row(58, 6, &cells)
            }
            Expr::Ident(arg0, arg1) => {
                let cells = [arg0.pack(s), arg1.pack(s)];
                s.row(58, 7, &cells)
            }
            Expr::Member(arg0, arg1, arg2) => {
                let cells = [arg0.pack(s), arg1.pack(s), arg2.pack(s)];
                s.row(58, 8, &cells)
            }
            Expr::RecordUpdate { base, fields, span } => {
                let cells = [base.pack(s), fields.pack(s), span.pack(s)];
                s.row(58, 9, &cells)
            }
            Expr::Call(arg0, arg1, arg2) => {
                let cells = [arg0.pack(s), arg1.pack(s), arg2.pack(s)];
                s.row(58, 10, &cells)
            }
            Expr::NamedArg(arg0, arg1, arg2) => {
                let cells = [arg0.pack(s), arg1.pack(s), arg2.pack(s)];
                s.row(58, 11, &cells)
            }
            Expr::Unary(arg0, arg1, arg2) => {
                let cells = [arg0.pack(s), arg1.pack(s), arg2.pack(s)];
                s.row(58, 12, &cells)
            }
            Expr::Binary(arg0, arg1, arg2, arg3) => {
                let cells = [arg0.pack(s), arg1.pack(s), arg2.pack(s), arg3.pack(s)];
                s.row(58, 13, &cells)
            }
            Expr::Ternary(arg0, arg1, arg2, arg3) => {
                let cells = [arg0.pack(s), arg1.pack(s), arg2.pack(s), arg3.pack(s)];
                s.row(58, 14, &cells)
            }
            Expr::Match {
                subject,
                var,
                some,
                none,
                span,
            } => {
                let cells = [
                    subject.pack(s),
                    var.pack(s),
                    some.pack(s),
                    none.pack(s),
                    span.pack(s),
                ];
                s.row(58, 15, &cells)
            }
            Expr::ParseId {
                entity,
                carrier,
                expr,
                span,
            } => {
                let cells = [entity.pack(s), carrier.pack(s), expr.pack(s), span.pack(s)];
                s.row(58, 16, &cells)
            }
            Expr::EnumVariant {
                enum_name,
                variant,
                args,
                span,
            } => {
                let cells = [
                    enum_name.pack(s),
                    variant.pack(s),
                    args.pack(s),
                    span.pack(s),
                ];
                s.row(58, 17, &cells)
            }
            Expr::EnumMatch {
                subject,
                outcome,
                arms,
                span,
            } => {
                let cells = [subject.pack(s), outcome.pack(s), arms.pack(s), span.pack(s)];
                s.row(58, 18, &cells)
            }
            Expr::Hole(arg0) => {
                let cells = [arg0.pack(s)];
                s.row(58, 19, &cells)
            }
            Expr::OutcomeIs {
                subject,
                variant,
                span,
            } => {
                let cells = [subject.pack(s), variant.pack(s), span.pack(s)];
                s.row(58, 20, &cells)
            }
            Expr::Arrow { params, body, span } => {
                let cells = [params.pack(s), body.pack(s), span.pack(s)];
                s.row(58, 21, &cells)
            }
            Expr::Let {
                name,
                value,
                body,
                span,
            } => {
                let cells = [name.pack(s), value.pack(s), body.pack(s), span.pack(s)];
                s.row(58, 22, &cells)
            }
            Expr::Typed(arg0, arg1, arg2) => {
                let cells = [arg0.pack(s), arg1.pack(s), arg2.pack(s)];
                s.row(58, 23, &cells)
            }
        }
    }
}
impl Pack for TemplatePart {
    fn pack(&self, s: &mut Store) -> u64 {
        match self {
            TemplatePart::Text(arg0) => {
                let cells = [arg0.pack(s)];
                s.row(59, 0, &cells)
            }
            TemplatePart::Expr(arg0) => {
                let cells = [arg0.pack(s)];
                s.row(59, 1, &cells)
            }
        }
    }
}
impl Pack for OutcomeVariant {
    fn pack(&self, s: &mut Store) -> u64 {
        match self {
            OutcomeVariant::Ok => {
                let cells = [];
                s.row(78, 0, &cells)
            }
            OutcomeVariant::Pending => {
                let cells = [];
                s.row(78, 1, &cells)
            }
            OutcomeVariant::Failed => {
                let cells = [];
                s.row(78, 2, &cells)
            }
            OutcomeVariant::Idle => {
                let cells = [];
                s.row(78, 3, &cells)
            }
        }
    }
}
impl Pack for OutcomeSubject {
    fn pack(&self, s: &mut Store) -> u64 {
        match self {
            OutcomeSubject {
                name,
                is_mutation,
                gate,
            } => {
                let cells = [name.pack(s), is_mutation.pack(s), gate.pack(s)];
                s.row(79, 0, &cells)
            }
        }
    }
}
impl Pack for MatchPattern {
    fn pack(&self, s: &mut Store) -> u64 {
        match self {
            MatchPattern::Variant {
                qualifier,
                variant,
                bindings,
            } => {
                let cells = [qualifier.pack(s), variant.pack(s), bindings.pack(s)];
                s.row(80, 0, &cells)
            }
            MatchPattern::StrLits(arg0) => {
                let cells = [arg0.pack(s)];
                s.row(80, 1, &cells)
            }
            MatchPattern::Wildcard => {
                let cells = [];
                s.row(80, 2, &cells)
            }
        }
    }
}
impl Pack for EnumMatchArm {
    fn pack(&self, s: &mut Store) -> u64 {
        match self {
            EnumMatchArm {
                pattern,
                body,
                span,
            } => {
                let cells = [pattern.pack(s), body.pack(s), span.pack(s)];
                s.row(81, 0, &cells)
            }
        }
    }
}
impl Pack for TestDecl {
    fn pack(&self, s: &mut Store) -> u64 {
        match self {
            TestDecl {
                name,
                hosts,
                steps,
                span,
            } => {
                let cells = [name.pack(s), hosts.pack(s), steps.pack(s), span.pack(s)];
                s.row(161, 0, &cells)
            }
        }
    }
}
impl Pack for Step {
    fn pack(&self, s: &mut Store) -> u64 {
        match self {
            Step::Tap {
                target,
                form,
                modifiers,
                span,
            } => {
                let cells = [
                    target.pack(s),
                    form.pack(s),
                    modifiers.pack(s),
                    span.pack(s),
                ];
                s.row(163, 0, &cells)
            }
            Step::Drag {
                target,
                dx,
                dy,
                to,
                from,
                mouse,
                into,
                press,
                over,
                hold,
                during,
                span,
            } => {
                let cells = [
                    target.pack(s),
                    dx.pack(s),
                    dy.pack(s),
                    to.pack(s),
                    from.pack(s),
                    mouse.pack(s),
                    into.pack(s),
                    press.pack(s),
                    over.pack(s),
                    hold.pack(s),
                    during.pack(s),
                    span.pack(s),
                ];
                s.row(163, 1, &cells)
            }
            Step::Size {
                width,
                height,
                span,
            } => {
                let cells = [width.pack(s), height.pack(s), span.pack(s)];
                s.row(163, 2, &cells)
            }
            Step::Epoch { value, span } => {
                let cells = [value.pack(s), span.pack(s)];
                s.row(163, 3, &cells)
            }
            Step::TimeZone { zone, span } => {
                let cells = [zone.pack(s), span.pack(s)];
                s.row(163, 4, &cells)
            }
            Step::At { location, span } => {
                let cells = [location.pack(s), span.pack(s)];
                s.row(163, 5, &cells)
            }
            Step::Locale { tag, span } => {
                let cells = [tag.pack(s), span.pack(s)];
                s.row(163, 6, &cells)
            }
            Step::Prefer { name, value, span } => {
                let cells = [name.pack(s), value.pack(s), span.pack(s)];
                s.row(163, 7, &cells)
            }
            Step::BeforeData { span } => {
                let cells = [span.pack(s)];
                s.row(163, 8, &cells)
            }
            Step::AnswerFetch {
                prefix,
                method,
                status,
                headers,
                body,
                span,
            } => {
                let cells = [
                    prefix.pack(s),
                    method.pack(s),
                    status.pack(s),
                    headers.pack(s),
                    body.pack(s),
                    span.pack(s),
                ];
                s.row(163, 9, &cells)
            }
            Step::FailFetch {
                prefix,
                kind,
                times,
                span,
            } => {
                let cells = [prefix.pack(s), kind.pack(s), times.pack(s), span.pack(s)];
                s.row(163, 10, &cells)
            }
            Step::FailCall {
                source,
                kind,
                times,
                span,
            } => {
                let cells = [source.pack(s), kind.pack(s), times.pack(s), span.pack(s)];
                s.row(163, 11, &cells)
            }
            Step::PassFetch { prefix, span } => {
                let cells = [prefix.pack(s), span.pack(s)];
                s.row(163, 12, &cells)
            }
            Step::Request {
                method,
                path,
                body,
                persona,
                status,
                span,
            } => {
                let cells = [
                    method.pack(s),
                    path.pack(s),
                    body.pack(s),
                    persona.pack(s),
                    status.pack(s),
                    span.pack(s),
                ];
                s.row(163, 13, &cells)
            }
            Step::Fresh { seed, span } => {
                let cells = [seed.pack(s), span.pack(s)];
                s.row(163, 14, &cells)
            }
            Step::Seed { seed, span } => {
                let cells = [seed.pack(s), span.pack(s)];
                s.row(163, 15, &cells)
            }
            Step::Type {
                target,
                text,
                append,
                span,
            } => {
                let cells = [target.pack(s), text.pack(s), append.pack(s), span.pack(s)];
                s.row(163, 16, &cells)
            }
            Step::Key {
                target,
                key,
                phase,
                duration,
                span,
            } => {
                let cells = [
                    target.pack(s),
                    key.pack(s),
                    phase.pack(s),
                    duration.pack(s),
                    span.pack(s),
                ];
                s.row(163, 17, &cells)
            }
            Step::Pick {
                target,
                paths,
                span,
            } => {
                let cells = [target.pack(s), paths.pack(s), span.pack(s)];
                s.row(163, 18, &cells)
            }
            Step::Authorize { cancel, span } => {
                let cells = [cancel.pack(s), span.pack(s)];
                s.row(163, 19, &cells)
            }
            Step::Clipboard {
                target,
                edit,
                text,
                span,
            } => {
                let cells = [target.pack(s), edit.pack(s), text.pack(s), span.pack(s)];
                s.row(163, 20, &cells)
            }
            Step::Clock { arg, span } => {
                let cells = [arg.pack(s), span.pack(s)];
                s.row(163, 21, &cells)
            }
            Step::Rotate { orientation, span } => {
                let cells = [orientation.pack(s), span.pack(s)];
                s.row(163, 22, &cells)
            }
            Step::Fold { degrees, span } => {
                let cells = [degrees.pack(s), span.pack(s)];
                s.row(163, 23, &cells)
            }
            Step::AwaitKeyboard { overlap, span } => {
                let cells = [overlap.pack(s), span.pack(s)];
                s.row(163, 24, &cells)
            }
            Step::Resize {
                width,
                height,
                span,
            } => {
                let cells = [width.pack(s), height.pack(s), span.pack(s)];
                s.row(163, 25, &cells)
            }
            Step::Screenshot { path, span } => {
                let cells = [path.pack(s), span.pack(s)];
                s.row(163, 26, &cells)
            }
            Step::ExpectRefusal { target, span } => {
                let cells = [target.pack(s), span.pack(s)];
                s.row(163, 27, &cells)
            }
            Step::ExpectTree {
                target,
                present,
                span,
            } => {
                let cells = [target.pack(s), present.pack(s), span.pack(s)];
                s.row(163, 28, &cells)
            }
            Step::ExpectDisabled {
                target,
                disabled,
                span,
            } => {
                let cells = [target.pack(s), disabled.pack(s), span.pack(s)];
                s.row(163, 29, &cells)
            }
            Step::ExpectFocused { target, span } => {
                let cells = [target.pack(s), span.pack(s)];
                s.row(163, 30, &cells)
            }
            Step::ExpectLayout {
                target,
                dimension,
                comparison,
                value,
                tolerance,
                span,
            } => {
                let cells = [
                    target.pack(s),
                    dimension.pack(s),
                    comparison.pack(s),
                    value.pack(s),
                    tolerance.pack(s),
                    span.pack(s),
                ];
                s.row(163, 31, &cells)
            }
            Step::ExpectText {
                target,
                value,
                span,
            } => {
                let cells = [target.pack(s), value.pack(s), span.pack(s)];
                s.row(163, 32, &cells)
            }
            Step::Reload { span } => {
                let cells = [span.pack(s)];
                s.row(163, 33, &cells)
            }
            Step::Close { span } => {
                let cells = [span.pack(s)];
                s.row(163, 34, &cells)
            }
            Step::Back { span } => {
                let cells = [span.pack(s)];
                s.row(163, 35, &cells)
            }
            Step::ExpectState {
                name,
                comparison,
                value,
                span,
            } => {
                let cells = [
                    name.pack(s),
                    comparison.pack(s),
                    value.pack(s),
                    span.pack(s),
                ];
                s.row(163, 36, &cells)
            }
            Step::ExpectMediaSession { field, value, span } => {
                let cells = [field.pack(s), value.pack(s), span.pack(s)];
                s.row(163, 37, &cells)
            }
            Step::ExpectMediaSessionAction {
                action,
                present,
                span,
            } => {
                let cells = [action.pack(s), present.pack(s), span.pack(s)];
                s.row(163, 38, &cells)
            }
            Step::ExpectSound {
                src,
                present,
                at,
                gain,
                ends,
                playback_rate,
                pan,
                by,
                span,
            } => {
                let cells = [
                    src.pack(s),
                    present.pack(s),
                    at.pack(s),
                    gain.pack(s),
                    ends.pack(s),
                    playback_rate.pack(s),
                    pan.pack(s),
                    by.pack(s),
                    span.pack(s),
                ];
                s.row(163, 39, &cells)
            }
            Step::ExpectWakelock { held, span } => {
                let cells = [held.pack(s), span.pack(s)];
                s.row(163, 40, &cells)
            }
            Step::Midi { step, span } => {
                let cells = [step.pack(s), span.pack(s)];
                s.row(163, 41, &cells)
            }
            Step::Perf { steps, span } => {
                let cells = [steps.pack(s), span.pack(s)];
                s.row(163, 42, &cells)
            }
            Step::ExpectPerf {
                subject,
                target,
                at_most,
                value,
                span,
            } => {
                let cells = [
                    subject.pack(s),
                    target.pack(s),
                    at_most.pack(s),
                    value.pack(s),
                    span.pack(s),
                ];
                s.row(163, 43, &cells)
            }
            Step::ExpectRequest {
                method,
                url,
                body,
                span,
            } => {
                let cells = [method.pack(s), url.pack(s), body.pack(s), span.pack(s)];
                s.row(163, 44, &cells)
            }
            Step::ExpectNoRequests { span } => {
                let cells = [span.pack(s)];
                s.row(163, 45, &cells)
            }
            Step::ExpectNoFailures { span } => {
                let cells = [span.pack(s)];
                s.row(163, 46, &cells)
            }
        }
    }
}
impl Pack for TapForm {
    fn pack(&self, s: &mut Store) -> u64 {
        match self {
            TapForm::Press => {
                let cells = [];
                s.row(157, 0, &cells)
            }
            TapForm::Hover => {
                let cells = [];
                s.row(157, 1, &cells)
            }
            TapForm::Dblclick => {
                let cells = [];
                s.row(157, 2, &cells)
            }
            TapForm::Contextmenu => {
                let cells = [];
                s.row(157, 3, &cells)
            }
            TapForm::Into(arg0) => {
                let cells = [arg0.pack(s)];
                s.row(157, 4, &cells)
            }
            TapForm::History(arg0) => {
                let cells = [arg0.pack(s)];
                s.row(157, 5, &cells)
            }
            TapForm::Pinch { scale, at } => {
                let cells = [scale.pack(s), at.pack(s)];
                s.row(157, 6, &cells)
            }
            TapForm::Wheel { dx, dy } => {
                let cells = [dx.pack(s), dy.pack(s)];
                s.row(157, 7, &cells)
            }
            TapForm::MediaSession { action, seconds } => {
                let cells = [action.pack(s), seconds.pack(s)];
                s.row(157, 8, &cells)
            }
        }
    }
}
impl Pack for StateComparison {
    fn pack(&self, s: &mut Store) -> u64 {
        match self {
            StateComparison::Equal => {
                let cells = [];
                s.row(158, 0, &cells)
            }
            StateComparison::AtLeast => {
                let cells = [];
                s.row(158, 1, &cells)
            }
            StateComparison::AtMost => {
                let cells = [];
                s.row(158, 2, &cells)
            }
            StateComparison::In => {
                let cells = [];
                s.row(158, 3, &cells)
            }
        }
    }
}
impl Pack for FetchFailure {
    fn pack(&self, s: &mut Store) -> u64 {
        match self {
            FetchFailure::Timeout => {
                let cells = [];
                s.row(159, 0, &cells)
            }
            FetchFailure::Refused => {
                let cells = [];
                s.row(159, 1, &cells)
            }
            FetchFailure::Status => {
                let cells = [];
                s.row(159, 2, &cells)
            }
            FetchFailure::Decode => {
                let cells = [];
                s.row(159, 3, &cells)
            }
        }
    }
}
impl Pack for CallFailure {
    fn pack(&self, s: &mut Store) -> u64 {
        match self {
            CallFailure::UnknownSource => {
                let cells = [];
                s.row(160, 0, &cells)
            }
            CallFailure::BadArguments => {
                let cells = [];
                s.row(160, 1, &cells)
            }
            CallFailure::Unavailable => {
                let cells = [];
                s.row(160, 2, &cells)
            }
        }
    }
}
impl Pack for LayoutOperand {
    fn pack(&self, s: &mut Store) -> u64 {
        match self {
            LayoutOperand::Points(arg0) => {
                let cells = [arg0.pack(s)];
                s.row(162, 0, &cells)
            }
            LayoutOperand::BoxMeasure {
                target,
                dimension,
                offset,
            } => {
                let cells = [target.pack(s), dimension.pack(s), offset.pack(s)];
                s.row(162, 1, &cells)
            }
        }
    }
}
impl Pack for MidiStep {
    fn pack(&self, s: &mut Store) -> u64 {
        match self {
            MidiStep::Prefer {
                state,
                inputs,
                outputs,
            } => {
                let cells = [state.pack(s), inputs.pack(s), outputs.pack(s)];
                s.row(136, 0, &cells)
            }
            MidiStep::Tap { input, data } => {
                let cells = [input.pack(s), data.pack(s)];
                s.row(136, 1, &cells)
            }
            MidiStep::TapClock { input, bpm, ms } => {
                let cells = [input.pack(s), bpm.pack(s), ms.pack(s)];
                s.row(136, 2, &cells)
            }
            MidiStep::Expect {
                output,
                data,
                at,
                present,
            } => {
                let cells = [output.pack(s), data.pack(s), at.pack(s), present.pack(s)];
                s.row(136, 3, &cells)
            }
        }
    }
}
impl Pack for PropertyDecl {
    fn pack(&self, s: &mut Store) -> u64 {
        match self {
            PropertyDecl {
                span,
                kind,
                name,
                lines,
            } => {
                let cells = [span.pack(s), kind.pack(s), name.pack(s), lines.pack(s)];
                s.row(71, 0, &cells)
            }
        }
    }
}
impl Pack for PropertyLine {
    fn pack(&self, s: &mut Store) -> u64 {
        match self {
            PropertyLine { span, form } => {
                let cells = [span.pack(s), form.pack(s)];
                s.row(73, 0, &cells)
            }
        }
    }
}
impl Pack for PropertyForm {
    fn pack(&self, s: &mut Store) -> u64 {
        match self {
            PropertyForm::Hold { name, test } => {
                let cells = [name.pack(s), test.pack(s)];
                s.row(74, 0, &cells)
            }
            PropertyForm::Expr(arg0) => {
                let cells = [arg0.pack(s)];
                s.row(74, 1, &cells)
            }
            PropertyForm::OnlyWrites(arg0) => {
                let cells = [arg0.pack(s)];
                s.row(74, 2, &cells)
            }
            PropertyForm::Command { name, args } => {
                let cells = [name.pack(s), args.pack(s)];
                s.row(74, 3, &cells)
            }
        }
    }
}
impl Pack for PropertyValue {
    fn pack(&self, s: &mut Store) -> u64 {
        match self {
            PropertyValue::Number(arg0) => {
                let cells = [arg0.pack(s)];
                s.row(76, 0, &cells)
            }
            PropertyValue::String(arg0) => {
                let cells = [arg0.pack(s)];
                s.row(76, 1, &cells)
            }
            PropertyValue::Bool(arg0) => {
                let cells = [arg0.pack(s)];
                s.row(76, 2, &cells)
            }
            PropertyValue::None => {
                let cells = [];
                s.row(76, 3, &cells)
            }
            PropertyValue::Some => {
                let cells = [];
                s.row(76, 4, &cells)
            }
            PropertyValue::EmptyList => {
                let cells = [];
                s.row(76, 5, &cells)
            }
        }
    }
}
impl Pack for PropertyTest {
    fn pack(&self, s: &mut Store) -> u64 {
        match self {
            PropertyTest::Equal(arg0) => {
                let cells = [arg0.pack(s)];
                s.row(77, 0, &cells)
            }
            PropertyTest::Old => {
                let cells = [];
                s.row(77, 1, &cells)
            }
            PropertyTest::Add(arg0) => {
                let cells = [arg0.pack(s)];
                s.row(77, 2, &cells)
            }
            PropertyTest::Subtract(arg0) => {
                let cells = [arg0.pack(s)];
                s.row(77, 3, &cells)
            }
            PropertyTest::NotOld => {
                let cells = [];
                s.row(77, 4, &cells)
            }
            PropertyTest::In(arg0) => {
                let cells = [arg0.pack(s)];
                s.row(77, 5, &cells)
            }
            PropertyTest::AtLeast(arg0) => {
                let cells = [arg0.pack(s)];
                s.row(77, 6, &cells)
            }
            PropertyTest::AtMost(arg0) => {
                let cells = [arg0.pack(s)];
                s.row(77, 7, &cells)
            }
            PropertyTest::Whole => {
                let cells = [];
                s.row(77, 8, &cells)
            }
            PropertyTest::Stays(arg0) => {
                let cells = [arg0.pack(s)];
                s.row(77, 9, &cells)
            }
        }
    }
}
impl Pack for PropertyKind {
    fn pack(&self, s: &mut Store) -> u64 {
        match self {
            PropertyKind::Always => {
                let cells = [];
                s.row(72, 0, &cells)
            }
            PropertyKind::After(arg0) => {
                let cells = [arg0.pack(s)];
                s.row(72, 1, &cells)
            }
            PropertyKind::Clock => {
                let cells = [];
                s.row(72, 2, &cells)
            }
            PropertyKind::NeverRefuses => {
                let cells = [];
                s.row(72, 3, &cells)
            }
        }
    }
}
