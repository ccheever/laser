impl Document {
    fn step(&self, id: u64) -> Step {
        let a = self.fields(id);
        match self.rows[id as usize * 4 + 1] {
            0 => Step::Tap {
                target: self.string(a[0]),
                form: self.tapform(a[1]),
                modifiers: self.string(a[2]),
                span: self.span(a[3]),
            },
            1 => Step::Drag {
                target: self.string(a[0]),
                dx: f64::from_bits(a[1]),
                dy: f64::from_bits(a[2]),
                to: (a[3] != NONE).then(|| self.destination(a[3])),
                from: (a[4] != NONE).then(|| self.point(a[4])),
                mouse: a[5] != 0,
                into: (a[6] != NONE).then(|| self.string(a[6])),
                press: (a[7] != NONE).then(|| f64::from_bits(self.fields(a[7])[0])),
                over: (a[8] != NONE).then(|| f64::from_bits(self.fields(a[8])[0])),
                hold: (a[9] != NONE).then(|| f64::from_bits(self.fields(a[9])[0])),
                during: self.list(a[10]).map(|x| self.string(x)).collect(),
                span: self.span(a[11]),
            },
            2 => Step::Size {
                width: f64::from_bits(a[0]),
                height: f64::from_bits(a[1]),
                span: self.span(a[2]),
            },
            3 => Step::Epoch {
                value: self.string(a[0]),
                span: self.span(a[1]),
            },
            4 => Step::TimeZone {
                zone: self.string(a[0]),
                span: self.span(a[1]),
            },
            5 => Step::At {
                location: self.string(a[0]),
                span: self.span(a[1]),
            },
            6 => Step::Locale {
                tag: self.string(a[0]),
                span: self.span(a[1]),
            },
            7 => Step::Prefer {
                name: self.string(a[0]),
                value: self.string(a[1]),
                span: self.span(a[2]),
            },
            8 => Step::BeforeData {
                span: self.span(a[0]),
            },
            9 => Step::AnswerFetch {
                prefix: self.string(a[0]),
                method: (a[1] != NONE).then(|| self.string(a[1])),
                status: a[2].try_into().unwrap(),
                headers: self
                    .list(a[3])
                    .map(|x| {
                        (
                            self.string(self.fields(x)[0]),
                            self.string(self.fields(x)[1]),
                        )
                    })
                    .collect(),
                body: self.string(a[4]),
                span: self.span(a[5]),
            },
            10 => Step::FailFetch {
                prefix: self.string(a[0]),
                kind: (a[1] != NONE).then(|| {
                    [
                        FetchFailure::Timeout,
                        FetchFailure::Refused,
                        FetchFailure::Status,
                        FetchFailure::Decode,
                    ][self.fields(a[1])[0] as usize]
                }),
                times: (a[2] != NONE).then(|| self.fields(a[2])[0].try_into().unwrap()),
                span: self.span(a[3]),
            },
            11 => Step::FailCall {
                source: self.string(a[0]),
                kind: [
                    CallFailure::UnknownSource,
                    CallFailure::BadArguments,
                    CallFailure::Unavailable,
                ][a[1] as usize],
                times: a[2].try_into().unwrap(),
                span: self.span(a[3]),
            },
            12 => Step::PassFetch {
                prefix: self.string(a[0]),
                span: self.span(a[1]),
            },
            13 => Step::Request {
                method: self.string(a[0]),
                path: self.string(a[1]),
                body: (a[2] != NONE).then(|| self.string(a[2])),
                persona: (a[3] != NONE).then(|| self.string(a[3])),
                status: (a[4] != NONE).then(|| self.fields(a[4])[0].try_into().unwrap()),
                span: self.span(a[5]),
            },
            14 => Step::Fresh {
                seed: (a[0] != NONE).then(|| self.string(a[0])),
                span: self.span(a[1]),
            },
            15 => Step::Seed {
                seed: f64::from_bits(a[0]),
                span: self.span(a[1]),
            },
            16 => Step::Type {
                target: self.string(a[0]),
                text: self.string(a[1]),
                append: a[2] != 0,
                span: self.span(a[3]),
            },
            17 => Step::Key {
                target: self.string(a[0]),
                key: self.string(a[1]),
                phase: (a[2] != NONE).then(|| self.string(a[2])),
                duration: (a[3] != NONE).then(|| f64::from_bits(self.fields(a[3])[0])),
                span: self.span(a[4]),
            },
            18 => Step::Pick {
                target: self.string(a[0]),
                paths: self.list(a[1]).map(|x| self.string(x)).collect(),
                span: self.span(a[2]),
            },
            19 => Step::Authorize {
                cancel: a[0] != 0,
                span: self.span(a[1]),
            },
            20 => Step::Clipboard {
                target: self.string(a[0]),
                edit: self.string(a[1]),
                text: self.string(a[2]),
                span: self.span(a[3]),
            },
            21 => Step::Clock {
                arg: self.string(a[0]),
                span: self.span(a[1]),
            },
            22 => Step::Rotate {
                orientation: self.string(a[0]),
                span: self.span(a[1]),
            },
            23 => Step::Fold {
                degrees: f64::from_bits(a[0]),
                span: self.span(a[1]),
            },
            24 => Step::AwaitKeyboard {
                overlap: a[0] != 0,
                span: self.span(a[1]),
            },
            25 => Step::Resize {
                width: f64::from_bits(a[0]),
                height: f64::from_bits(a[1]),
                span: self.span(a[2]),
            },
            26 => Step::Screenshot {
                path: self.string(a[0]),
                span: self.span(a[1]),
            },
            27 => Step::ExpectRefusal {
                target: self.string(a[0]),
                span: self.span(a[1]),
            },
            28 => Step::ExpectTree {
                target: self.string(a[0]),
                present: a[1] != 0,
                span: self.span(a[2]),
            },
            29 => Step::ExpectDisabled {
                target: self.string(a[0]),
                disabled: a[1] != 0,
                span: self.span(a[2]),
            },
            30 => Step::ExpectFocused {
                target: self.string(a[0]),
                span: self.span(a[1]),
            },
            31 => Step::ExpectLayout {
                target: self.string(a[0]),
                dimension: self.string(a[1]),
                comparison: [
                    StateComparison::Equal,
                    StateComparison::AtLeast,
                    StateComparison::AtMost,
                    StateComparison::In,
                ][a[2] as usize],
                value: self.layoutoperand(a[3]),
                tolerance: (a[4] != NONE).then(|| f64::from_bits(self.fields(a[4])[0])),
                span: self.span(a[5]),
            },
            32 => Step::ExpectText {
                target: self.string(a[0]),
                value: self.string(a[1]),
                span: self.span(a[2]),
            },
            33 => Step::Reload {
                span: self.span(a[0]),
            },
            34 => Step::Close {
                span: self.span(a[0]),
            },
            35 => Step::Back {
                span: self.span(a[0]),
            },
            36 => Step::ExpectState {
                name: self.string(a[0]),
                comparison: [
                    StateComparison::Equal,
                    StateComparison::AtLeast,
                    StateComparison::AtMost,
                    StateComparison::In,
                ][a[1] as usize],
                value: self.expr(a[2]),
                span: self.span(a[3]),
            },
            37 => Step::ExpectMediaSession {
                field: self.string(a[0]),
                value: (a[1] != NONE).then(|| self.string(a[1])),
                span: self.span(a[2]),
            },
            38 => Step::ExpectMediaSessionAction {
                action: self.string(a[0]),
                present: a[1] != 0,
                span: self.span(a[2]),
            },
            39 => Step::ExpectSound {
                src: self.string(a[0]),
                present: a[1] != 0,
                at: (a[2] != NONE).then(|| f64::from_bits(self.fields(a[2])[0])),
                gain: (a[3] != NONE).then(|| f64::from_bits(self.fields(a[3])[0])),
                ends: (a[4] != NONE).then(|| f64::from_bits(self.fields(a[4])[0])),
                playback_rate: (a[5] != NONE).then(|| f64::from_bits(self.fields(a[5])[0])),
                pan: (a[6] != NONE).then(|| f64::from_bits(self.fields(a[6])[0])),
                by: (a[7] != NONE).then(|| self.string(a[7])),
                span: self.span(a[8]),
            },
            40 => Step::ExpectWakelock {
                held: a[0] != 0,
                span: self.span(a[1]),
            },
            41 => Step::Midi {
                step: self.midistep(a[0]),
                span: self.span(a[1]),
            },
            42 => Step::Perf {
                steps: self.list(a[0]).map(|x| self.step(x)).collect(),
                span: self.span(a[1]),
            },
            43 => Step::ExpectPerf {
                subject: self.string(a[0]),
                target: self.string(a[1]),
                at_most: a[2] != 0,
                value: a[3].try_into().unwrap(),
                span: self.span(a[4]),
            },
            44 => Step::ExpectRequest {
                method: self.string(a[0]),
                url: self.string(a[1]),
                body: (a[2] != NONE).then(|| self.string(a[2])),
                span: self.span(a[3]),
            },
            45 => Step::ExpectNoRequests {
                span: self.span(a[0]),
            },
            46 => Step::ExpectNoFailures {
                span: self.span(a[0]),
            },
            _ => panic!("invalid K Step tag"),
        }
    }
    fn tapform(&self, id: u64) -> TapForm {
        let a = self.fields(id);
        match self.rows[id as usize * 4 + 1] {
            0 => TapForm::Press,
            1 => TapForm::Hover,
            2 => TapForm::Dblclick,
            3 => TapForm::Contextmenu,
            4 => TapForm::Into(self.string(a[0])),
            5 => TapForm::History(i32::from_ne_bytes(
                u32::try_from(a[0]).unwrap().to_ne_bytes(),
            )),
            6 => TapForm::Pinch {
                scale: f64::from_bits(a[0]),
                at: (a[1] != NONE).then(|| self.point(a[1])),
            },
            7 => TapForm::Wheel {
                dx: f64::from_bits(a[0]),
                dy: f64::from_bits(a[1]),
            },
            8 => TapForm::MediaSession {
                action: self.string(a[0]),
                seconds: (a[1] != NONE).then(|| f64::from_bits(self.fields(a[1])[0])),
            },
            _ => panic!("invalid K TapForm tag"),
        }
    }
    fn midistep(&self, id: u64) -> MidiStep {
        let a = self.fields(id);
        match self.rows[id as usize * 4 + 1] {
            0 => MidiStep::Prefer {
                state: (a[0] != NONE).then(|| self.string(a[0])),
                inputs: (a[1] != NONE).then(|| self.list(a[1]).map(|x| self.string(x)).collect()),
                outputs: (a[2] != NONE).then(|| self.list(a[2]).map(|x| self.string(x)).collect()),
            },
            1 => MidiStep::Tap {
                input: self.string(a[0]),
                data: self.list(a[1]).map(|x| x.try_into().unwrap()).collect(),
            },
            2 => MidiStep::TapClock {
                input: self.string(a[0]),
                bpm: f64::from_bits(a[1]),
                ms: f64::from_bits(a[2]),
            },
            3 => MidiStep::Expect {
                output: self.string(a[0]),
                data: self.list(a[1]).map(|x| x.try_into().unwrap()).collect(),
                at: (a[2] != NONE).then(|| f64::from_bits(self.fields(a[2])[0])),
                present: a[3] != 0,
            },
            _ => panic!("invalid K MidiStep tag"),
        }
    }
    fn layoutoperand(&self, id: u64) -> LayoutOperand {
        let a = self.fields(id);
        match self.rows[id as usize * 4 + 1] {
            0 => LayoutOperand::Points(f64::from_bits(a[0])),
            1 => LayoutOperand::BoxMeasure {
                target: self.string(a[0]),
                dimension: self.string(a[1]),
                offset: (a[2] != NONE).then(|| f64::from_bits(self.fields(a[2])[0])),
            },
            _ => panic!("invalid K LayoutOperand tag"),
        }
    }
    fn expr(&self, id: u64) -> Expr {
        let a = self.fields(id);
        match self.rows[id as usize * 4 + 1] {
            0 => Expr::Number(f64::from_bits(a[0]), self.span(a[1])),
            1 => Expr::Str(self.string(a[0]), self.span(a[1])),
            3 => Expr::Bool(a[0] != 0, self.span(a[1])),
            4 => Expr::None(self.span(a[0])),
            5 => Expr::List(
                self.list(a[0]).map(|x| self.expr(x)).collect(),
                self.span(a[1]),
            ),
            _ => panic!("invalid K Expr tag"),
        }
    }
}
