pub struct AppState {
    pub processes: Vec<ProcessInfo>,
    pub selected: usize,
    pub sort_mode: SortMode,
    pub should_quit: bool,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            processes: Vec::new(),
            selected: 0,
            sort_mode: SortMode::Cpu,
            should_quit: false,
        }
    }
}
