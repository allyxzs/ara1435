use std::io::{Read, Write};
use std::net::TcpListener;
use ara1435::nucleo::*;
use ara1435::grafico::grafico_svg;
use ara1435::web::PAGE;
const PORT:u16=14350;
fn respond(stream:&mut std::net::TcpStream,code:&str,ctype:&str,body:&str){
    let _=write!(stream,"HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",code,ctype,body.len(),body);
}
fn serve(){
    let listener=TcpListener::bind(("127.0.0.1",PORT)).expect("bind 127.0.0.1:14350");
    println!("ARA 1435 on http://127.0.0.1:{}",PORT);
    for stream in listener.incoming(){
        if let Ok(mut s)=stream{
            let mut buf=[0u8;8192]; let n=s.read(&mut buf).unwrap_or(0);
            let req=String::from_utf8_lossy(&buf[..n]).to_string();
            let first=req.lines().next().unwrap_or("").to_string();
            let body=req.split("\r\n\r\n").nth(1).unwrap_or("");
            if first.starts_with("GET / ") { respond(&mut s,"200 OK","text/html; charset=utf-8",PAGE); }
            else if first.starts_with("GET /api/health") { respond(&mut s,"200 OK","application/json","{\"ok\":true,\"agente\":\"ara1435\",\"porta\":14350}"); }
            else if first.starts_with("GET /api/demo") { respond(&mut s,"200 OK","application/json",&demo_json()); }
            else if first.starts_with("POST /api/explore") {
                let result=if let Some(f)=json_number(body,"frequency_hz"){explore_frequency(f)}
                    else if let Some(w)=json_number(body,"wavelength_m"){explore_wavelength(w)}
                    else { Err("wavelength_m or frequency_hz required".to_string()) };
                match result{
                    Ok(e)=>{ let j=format!("{{\"result\":{},\"summary\":{{\"band\":\"{}\",\"energy_ev\":{:e},\"telescope\":\"{}\"}}}}",exploration_json("custom",&e),e.band.name,e.energy_ev,esc(e.band.telescope));
                        respond(&mut s,"200 OK","application/json",&j); }
                    Err(e)=>respond(&mut s,"400 Bad Request","application/json",&format!("{{\"error\":\"{}\"}}",esc(&e))),
                }
            } else { respond(&mut s,"404 Not Found","application/json","{\"error\":\"not found\"}"); }
        }
    }
}
fn main(){
    let args:Vec<String>=std::env::args().skip(1).collect();
    let cmd=args.first().map(|s|s.as_str()).unwrap_or("demo");
    match cmd{
        "--version"=>println!("ara1435 1.0.0"),
        "demo"=>{
            println!("ARA 1435 — Spectrum Explorer (demo, 2026-12-18)");
            for (label,e) in demo_rows(){
                println!("- {:<18} {:<10} lambda {:>10.3e} m  f {:>10.3e} Hz  {:>10.3e} eV  {}",label,e.band.name,e.wavelength_m,e.frequency_hz,e.energy_ev,e.band.atmosphere);
            }
            println!("7 bands · radio to gamma · visible 2.48 eV");
        }
        "explore"=>{
            let path=args.get(1).expect("usage: ara1435 explore FILE");
            let text=std::fs::read_to_string(path).expect("read example");
            // split top-level objects naively by '{'
            let mut out=Vec::new();
            for chunk in text.split('{').skip(1){
                let label=json_string(&format!("{{{}",chunk),"label").unwrap_or_else(||"wave".into());
                let e=if let Some(f)=json_number(chunk,"frequency_hz"){explore_frequency(f)}
                      else if let Some(w)=json_number(chunk,"wavelength_m"){explore_wavelength(w)}
                      else { continue };
                out.push(exploration_json(&label,&e.expect("valid wave")));
            }
            println!("{{\"rows\":[{}]}}",out.join(","));
        }
        "grafico"=>{
            let out=args.get(1).map(|s|s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out,grafico_svg()).expect("write grafico"); println!("{}",out);
        }
        "serve"=>serve(),
        _=>{ eprintln!("usage: ara1435 [demo|explore FILE|grafico [OUT]|serve|--version]"); std::process::exit(2); }
    }
}
