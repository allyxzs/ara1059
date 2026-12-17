use std::process::ExitCode;
use ara1059::grafico::demo_grafico;
use ara1059::json;
use ara1059::nucleo::{demo_scenario, report, Scenario};
use ara1059::web;

fn usage() {
    eprintln!("ARA 1059 Recycling Lab\nUsage:\n  ara1059 demo\n  ara1059 simulate <scenario.json>\n  ara1059 grafico [path]\n  ara1059 serve\n  ara1059 --version");
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("--version") | Some("version") => { println!("ara1059 1.0.0"); ExitCode::SUCCESS }
        Some("demo") => {
            let s = demo_scenario();
            match s.simulate() {
                Ok(r) => { println!("{}", report(&s, &r)); ExitCode::SUCCESS }
                Err(e) => { eprintln!("error: {e}"); ExitCode::FAILURE }
            }
        }
        Some("simulate") => {
            let path = match args.get(1) { Some(p) => p, None => { usage(); return ExitCode::FAILURE; } };
            let text = match std::fs::read_to_string(path) {
                Ok(t) => t, Err(e) => { eprintln!("error reading {path}: {e}"); return ExitCode::FAILURE; }
            };
            let scenario = json::parse(&text).and_then(|v| Scenario::from_json(&v));
            match scenario {
                Ok(s) => match s.simulate() {
                    Ok(r) => { println!("{}", report(&s, &r)); ExitCode::SUCCESS }
                    Err(e) => { eprintln!("error: {e}"); ExitCode::FAILURE }
                },
                Err(e) => { eprintln!("error: {e}"); ExitCode::FAILURE }
            }
        }
        Some("grafico") => {
            let svg = demo_grafico();
            match args.get(1) {
                Some(path) => match std::fs::write(path, &svg) {
                    Ok(()) => { println!("wrote {path}"); ExitCode::SUCCESS }
                    Err(e) => { eprintln!("error: {e}"); ExitCode::FAILURE }
                },
                None => { print!("{svg}"); ExitCode::SUCCESS }
            }
        }
        Some("serve") => match web::serve() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => { eprintln!("error: {e}"); ExitCode::FAILURE }
        },
        _ => { usage(); ExitCode::FAILURE }
    }
}
