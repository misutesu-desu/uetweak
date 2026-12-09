mod games;
mod ini;
mod tweaks;
mod vdf;

fn main() {
    if std::env::args().any(|a| a == "--scan") {
        for game in games::scan_all() {
            let config = games::config_dir(&game);
            println!(
                "{} [{:?}] project={} config={}",
                game.name,
                game.store,
                game.project,
                config.map_or("not created yet".into(), |p| p.display().to_string())
            );
        }
    }
}
