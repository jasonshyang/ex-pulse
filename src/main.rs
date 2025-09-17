use std::{sync::Arc, time::{Duration, Instant}};

use ex_pulse::{config::Config, runner::Runner, storage::postgres::PostgresStorage};

const CONFIG_FILE_PATH: &str = "./config/config.json";

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    let config = Config::from_file(CONFIG_FILE_PATH)?;

    let runner = Arc::new(Runner::new(config));

    let runner_clone = runner.clone();
    ctrlc::set_handler(move || {
        tracing::info!("Ctrl-C received, shutting down...");
        runner_clone.shutdown();
    })?;

    let mut attempts = 0;
    let mut window_start = Instant::now();

    loop {
        match runner.run::<PostgresStorage>() {
            Ok(_) => {
                tracing::info!("Runner completed successfully.");
                break;
            }
            Err(e) => {
                tracing::error!("Runner failed: {:?}", e);

                if window_start.elapsed() > Duration::from_secs(60) {
                    attempts = 0;
                    window_start = Instant::now();
                }

                attempts += 1;

                if attempts >= 3 {
                    tracing::error!(
                        "Runner failed {} times within 60s. Exiting after 3s ...",
                        attempts
                    );
                    runner.shutdown();
                    std::thread::sleep(Duration::from_secs(3));
                    std::process::exit(1);
                }

                tracing::info!("Retrying in 5s (attempt {} of 3)...", attempts);
                std::thread::sleep(Duration::from_secs(5));
            }
        }
    }

    tracing::info!("Main loop finishing in 3s.");
    std::thread::sleep(Duration::from_secs(3));
    Ok(())
}
