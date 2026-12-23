//! Host smoke-check binary for Linux CI (`cargo run -p spectre-app`).

fn main() {
    let mut sim = spectre_sim::SimWorld::new(spectre_sim::FpsCap::Fps60);
    sim.transition(spectre_sim::GameState::Play);
    let cam = sim.step(
        spectre_sim::constants::SIM_FIXED_DT_SECS,
        &spectre_sim::InputState::default(),
        16.0 / 9.0,
    );
    let lb_cfg = spectre_app::lb_client::RemoteLbConfig::from_env();
    println!(
        "Spectre Overwatch Rust host slice OK — cam dist={:.1}m, remote_lb={}",
        cam.dist,
        lb_cfg.is_some()
    );
}
