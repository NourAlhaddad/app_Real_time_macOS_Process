fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut app = app::state::AppState::new();
    app.run()
}
