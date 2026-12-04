//! Process entry point: configuration, wiring and role selection.

mod config;

use config::SeedConfig;

fn main() {
    let seed = match SeedConfig::from_env(|key| std::env::var(key).ok()) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("invalid configuration: {error:?}");
            std::process::exit(1);
        }
    };

    match seed {
        Some(seed) => {
            let datasets = seed
                .datasets
                .iter()
                .map(|dataset| format!("{}={}", dataset.name, dataset.bucket))
                .collect::<Vec<_>>()
                .join(",");
            let credentials = !seed.access_key.is_empty() && !seed.secret_key.is_empty();
            println!(
                "pekwaab-server {}: endpoint={} region={} path_style={} credentials={} datasets=[{}] probe={} proxy_max={} cache={}s",
                env!("CARGO_PKG_VERSION"),
                seed.endpoint,
                seed.region,
                seed.force_path_style,
                credentials,
                datasets,
                seed.probe_object,
                seed.proxy_max_bytes,
                seed.proxy_cache_seconds
            );
        }
        None => println!(
            "pekwaab-server {}: seed disabled",
            env!("CARGO_PKG_VERSION")
        ),
    }
}
