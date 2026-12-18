use ara1919::grafico::grafico_svg;
use ara1919::json;
use ara1919::nucleo::{analisar, demo_request, print_result};
use ara1919::web;
use std::process::exit;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    let result: Result<(), String> = (|| {
        match cmd {
            "--version" | "version" => println!("ara1919 1.0.0"),
            "demo" => {
                println!("ARA 1919 — Seafood Freshness Guide (demo, 2026-12-18)");
                print_result(&analisar(&demo_request())?);
            }
            "freshness" => {
                let file = args.get(1).ok_or("usage: ara1919 freshness exemplo/pescado.json")?;
                let raw = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
                print_result(&analisar(&json::parse(&raw)?)?);
            }
            "grafico" => {
                let svg = grafico_svg(&analisar(&demo_request())?);
                if let Some(path) = args.get(1) {
                    std::fs::write(path, &svg).map_err(|e| e.to_string())?;
                    println!("grafico written to {}", path);
                } else {
                    print!("{}", svg);
                }
            }
            "serve" => web::serve().map_err(|e| e.to_string())?,
            _ => return Err("usage: ara1919 [demo|freshness <file>|grafico [path]|serve|--version]".into()),
        }
        Ok(())
    })();
    if let Err(e) = result {
        eprintln!("{}", e);
        exit(1);
    }
}
