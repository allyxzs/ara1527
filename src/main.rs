use std::io::{Read, Write};
use std::net::TcpListener;
use ara1527::{grafico, nucleo, web};
const PORT: u16 = 15270;
fn run_json(body: &str) -> String {
    let inp = nucleo::parse(body);
    match nucleo::compute(&inp) { Ok(out) => nucleo::to_json(&inp, &out),
        Err(e) => "{\"error\":\"".to_string() + &e + "\"}" }
}
fn serve() {
    let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("bind 127.0.0.1");
    println!("ARA 1527 http://127.0.0.1:{}", PORT);
    for stream in listener.incoming() {
        if let Ok(mut s) = stream {
            let mut buf = vec![0u8; 65536]; let mut total = 0usize;
            loop { match s.read(&mut buf[total..]) { Ok(0) => break, Ok(k) => {
                total += k;
                let text = String::from_utf8_lossy(&buf[..total]).to_string();
                if let Some(pos) = text.find("\r\n\r\n") {
                    let cl: usize = text[..pos].lines().find_map(|l| l.to_lowercase()
                        .strip_prefix("content-length:").map(|v| v.trim().parse().unwrap_or(0))).unwrap_or(0);
                    if total >= pos + 4 + cl { break; }
                } else if total >= buf.len() { break; }
            } Err(_) => break } }
            let req = String::from_utf8_lossy(&buf[..total]).to_string();
            let first = req.lines().next().unwrap_or("").to_string();
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
            let (code, ctype, payload) = if first.starts_with("GET / ") {
                ("200 OK", "text/html; charset=utf-8", web::PAGINA.to_string())
            } else if first.starts_with("GET /api/health") {
                ("200 OK", "application/json", "{\"ok\":true,\"agente\":\"ara1527\",\"porta\":".to_string() + &PORT.to_string() + "}")
            } else if first.starts_with("GET /api/demo") {
                let inp = nucleo::demo_input();
                ("200 OK", "application/json", nucleo::to_json(&inp, &nucleo::compute(&inp).unwrap()))
            } else if first.starts_with("POST /api/calculate") {
                ("200 OK", "application/json", run_json(&body))
            } else { ("404 Not Found", "application/json", "{\"error\":\"not found\"}".to_string()) };
            let resp = format!("HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                code, ctype, payload.len(), payload);
            let _ = s.write_all(resp.as_bytes());
        }
    }
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1527 1.0.0"),
        "demo" => { let inp = nucleo::demo_input();
            println!("{}", nucleo::to_json(&inp, &nucleo::compute(&inp).unwrap())); }
        "calculate" => {
            let file = args.get(2).unwrap_or_else(|| { eprintln!("usage: ara1527 calculate <file.json>"); std::process::exit(2); });
            let text = std::fs::read_to_string(file).unwrap_or_else(|e| { eprintln!("error: {}", e); std::process::exit(1); });
            let inp = nucleo::parse(&text);
            match nucleo::compute(&inp) { Ok(out) => println!("{}", nucleo::to_json(&inp, &out)),
                Err(e) => { eprintln!("error: {}", e); std::process::exit(1); } }
        }
        "grafico" => { let svg = grafico::grafico_svg();
            if let Some(f) = args.get(2) { std::fs::write(f, svg).expect("write grafico"); }
            else { print!("{}", svg); } }
        "serve" => serve(),
        _ => { eprintln!("commands: demo | calculate <file.json> | grafico [file] | serve | --version"); std::process::exit(2); }
    }
}
