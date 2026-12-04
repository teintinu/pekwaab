//! Process entry point: configuration, wiring and role selection.

use pekwaab_domain::RuleId;

fn main() {
    let sample = RuleId::parse("M1-THEME-001");
    match sample {
        Ok(rule) => println!("pekwaab-server {} (rule {rule})", env!("CARGO_PKG_VERSION")),
        Err(error) => {
            eprintln!("invalid built-in rule id: {error}");
            std::process::exit(1);
        }
    }
}
