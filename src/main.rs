use std::process::exit;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1551 1.0.0"),
        "demo" => {
            let p = ara1551::json::parse(ara1551::core::demo_json()).unwrap();
            println!("{}", ara1551::core::report_json(&ara1551::core::analyze(&p).unwrap()));
        }
        "ledger" => {
            let file = match args.get(2) { Some(f) => f, None => { eprintln!("usage: ara1551 ledger exemplo/entries.json"); exit(2); } };
            let text = std::fs::read_to_string(file).unwrap_or_else(|e| { eprintln!("{}", e); exit(1); });
            match ara1551::json::parse(&text).and_then(|p| ara1551::core::analyze(&p)) {
                Ok(r) => println!("{}", ara1551::core::report_json(&r)),
                Err(e) => { eprintln!("{}", e); exit(1); }
            }
        }
        "grafico" => {
            let out = args.get(2).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, ara1551::core::chart_svg()).unwrap();
            println!("wrote {}", out);
        }
        "serve" => { if let Err(e) = ara1551::web::serve() { eprintln!("{}", e); exit(1); } }
        _ => { eprintln!("usage: ara1551 demo|ledger <file>|grafico [out]|serve|--version"); exit(2); }
    }
}
