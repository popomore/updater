mod check;
mod config;
mod managers;
use managers::MANAGERS;
use std::{env, process::ExitCode};

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    let usage =
        "updater check [MANAGER] | updater managers | updater upgrade MANAGER NAME [--apply]";
    let command = args.first().map(String::as_str);
    if matches!(command, None | Some("--help" | "-h")) {
        println!("{usage}");
        return ExitCode::SUCCESS;
    }
    let config = match config::Config::load() {
        Ok(config) => config,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(2);
        }
    };
    if let Some(name) = args.get(1)
        && matches!(command, Some("check" | "upgrade"))
        && !config.enabled(name)
    {
        eprintln!("{name}: disabled in configuration");
        return ExitCode::from(2);
    }
    match command {
        Some("managers") if args.len() == 1 => {
            for m in MANAGERS {
                let suffix = if config.enabled(m.name()) {
                    ""
                } else {
                    " (disabled)"
                };
                println!("{}{suffix}", m.name());
            }
        }
        Some("upgrade") if args.len() == 3 || (args.len() == 4 && args[3] == "--apply") => {
            let Some(m) = MANAGERS.iter().find(|m| m.name() == args[1]) else {
                eprintln!("Unknown manager; run updater managers");
                return ExitCode::from(2);
            };
            if let Err(e) = m.upgrade(&args[2], args.len() == 4, config.timeout()) {
                eprintln!("{}: {e}", m.name());
                return ExitCode::FAILURE;
            }
        }
        Some("check") if args.len() <= 2 => {
            let mut checked = 0;
            let mut failed = false;
            let timeout = config.timeout();
            let mut jobs = Vec::new();
            for &m in MANAGERS {
                if let Some(name) = args.get(1) {
                    if name != m.name() {
                        continue;
                    }
                } else if !config.enabled(m.name()) || !m.detect() {
                    continue;
                }
                jobs.push((m, std::thread::spawn(move || m.check(timeout))));
            }
            for (m, job) in jobs {
                match job
                    .join()
                    .unwrap_or_else(|_| Err(std::io::Error::other("check worker panicked")))
                {
                    Ok(rows) => {
                        checked += 1;
                        println!("{}: {} outdated", m.name(), rows.len());
                        for row in rows {
                            println!("  {}  {} -> {}", row.name, row.current, row.candidate);
                        }
                    }
                    Err(e) if args.len() == 1 && e.kind() == std::io::ErrorKind::NotFound => {
                        eprintln!("{}: not installed, skipped", m.name())
                    }
                    Err(e) => {
                        eprintln!("{}: {e}", m.name());
                        failed = true;
                    }
                }
            }
            if failed {
                return ExitCode::FAILURE;
            }
            if checked == 0 {
                eprintln!("No matching manager; run updater managers");
                return ExitCode::FAILURE;
            }
        }
        _ => {
            eprintln!("{usage}");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
