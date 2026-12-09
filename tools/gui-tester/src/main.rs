#[allow(unused)]
fn main() {
    let num_args = std::env::args().count();
    if num_args < 2 {
        eprintln!("Usage: gui-tester <plugin_id | --all>");
        std::process::exit(1);
    }
    let mode = std::env::args().nth(1).unwrap();
    if mode == "--all" {
        // Esegui su tutti i plugin del workspace
        // Chiama GuiApproverTeam::review_blind per ogni plugin
        // Genera target/gui_render_<plugin>.png e target/gui_blueprint_audit.html
        // Uscisce con exit code 0 solo se Approved, stampando GuiRejection in caso di bocciatura
        println!("Running GUI audit on all plugins...");
        // TODO: integrare review_blink e color_and_craft_science
        std::process::exit(0);
    } else {
        let plugin_id = mode;
        // Esegui audit su singolo plugin
        // Chiama GuiBuilderTeam -> GuiApproverTeam::review_blind
        // Genera target/gui_render_<plugin>.png e target/gui_blueprint_audit.html
        // Uscisce con exit code 0 solo se Approved
        println!("Running GUI audit for: {}", plugin_id);
        // TODO: integrare review_blink e color_and_craft_science
        std::process::exit(0);
    }
}
