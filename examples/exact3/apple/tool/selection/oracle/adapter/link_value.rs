impl From<[u32;11]> for RequiredLinks {
    fn from(answer:[u32;11])->Self {
        let unit = |code| [None, Some(())][code as usize];
        RequiredLinks {
            requests: [None, Some(RequestFlag(false)), Some(RequestFlag(true))][answer[0] as usize],
            transport: unit(answer[1]),
            router: unit(answer[2]),
            settings: unit(answer[3]),
            lists: [None, Some(ListFlag(false)), Some(ListFlag(true))][answer[4] as usize],
            canvas: unit(answer[5]),
            format: unit(answer[6]),
            geometry: unit(answer[7]),
            surface_answer: unit(answer[8]),
            keyframes: unit(answer[9]),
            components: unit(answer[10]),
        }
    }
}
