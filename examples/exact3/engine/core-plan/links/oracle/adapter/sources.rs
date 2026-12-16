impl SourceLinks {
    const fn at(selector: u16) -> Self {
        use exact_core_data as d;
        let r = SOURCE_ROWS[selector as usize];
        Self {
            selector,
            viewport: match r[0] {
                0 => Some(d::viewport::project),
                u32::MAX => None,
                _ => panic!(),
            },
            terminal_surface: match r[1] {
                0 => Some(d::terminal_surface::project),
                u32::MAX => None,
                _ => panic!(),
            },
            host_facts: match r[2] {
                0 => Some(d::host_facts::project),
                1 => Some(d::host_facts::project_page),
                2 => Some(d::host_facts::project_with_page),
                u32::MAX => None,
                _ => panic!(),
            },
            page: r[3] != 0,
            accounts: r[4] != 0,
            members: r[5] != 0,
            paginated: r[6] != 0,
            lower: match r[7] {
                0 => d::READS,
                1 => d::HTTP_SENDS,
                3 => d::SOURCES,
                4 => d::MEMBER_READS,
                5 => d::MEMBER_HTTP_SENDS,
                7 => d::MEMBER_SOURCES,
                8 => d::paginated(false, false, false),
                9 => d::paginated(true, false, false),
                11 => d::paginated(true, true, false),
                12 => d::paginated(false, false, true),
                13 => d::paginated(true, false, true),
                15 => d::paginated(true, true, true),
                _ => panic!(),
            },
            sends: r[8] != 0,
            calls: r[9] != 0,
            schedule: r[10] != 0,
        }
    }

    const fn next(&self, op: usize) -> Self {
        Self::at(SOURCE_ROWS[self.selector as usize][11 + op] as u16)
    }

    pub const fn with_viewport(&self) -> Self { self.next(0) }
    pub const fn with_terminal_surface(&self) -> Self { self.next(1) }
    pub const fn with_host_facts(&self) -> Self { self.next(2) }
    pub const fn with_page(&self) -> Self { self.next(3) }
    pub const fn with_accounts(&self) -> Self { self.next(4) }
    pub const fn with_members(&self) -> Self { self.next(5) }
    pub const fn with_pages(&self) -> Self { self.next(6) }
    pub const fn reads_page(&self) -> bool { self.page }
    pub const fn has_schedule(&self) -> bool { self.schedule }
}
pub const READS: &SourceLinks = &SourceLinks::at(0);
pub const CALL_SENDS: &SourceLinks = &SourceLinks::at(128);
pub const HTTP_SENDS: &SourceLinks = &SourceLinks::at(256);
pub const SOURCES: &SourceLinks = &SourceLinks::at(384);
pub const SCHEDULED_HTTP_SENDS: &SourceLinks = &SourceLinks::at(512);
