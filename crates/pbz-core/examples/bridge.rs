//! Serves the app's calls over HTTP so the UI can run in a normal browser.
//!   bridge make <folder with index.json and N.json> <game folder>
//!   bridge serve <app data folder>
use pbz_core::{api::Studio, save::fixture};
use serde_json::{json, Value};
use std::{env, fs, io::{BufRead, BufReader, Read, Write}, net::TcpListener, path::Path};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match args[0].as_str() {
        "make" => {
            let (from, game) = (Path::new(&args[1]), Path::new(&args[2]));
            let index: Vec<Vec<Value>> = serde_json::from_slice(&fs::read(from.join("index.json")).unwrap()).unwrap();
            let slots = index.iter().map(|e| (e[1].as_str().unwrap().to_owned(), serde_json::from_slice(&fs::read(from.join(format!("{}.json", e[0]))).unwrap()).unwrap())).collect();
            let dir = game.join(format!("ProjectPBZ/Saved/SaveGames/Steam/{}", args[3]));
            fs::create_dir_all(&dir).unwrap();
            fs::create_dir_all(game.join("platform/steam")).unwrap();
            fs::write(game.join("platform/steam/PBZ.exe"), fixture::exe()).unwrap();
            fs::write(dir.join("PBZSaveGame.sav"), fixture::save(slots)).unwrap();
        }
        _ => {
            let mut studio = Studio::new(args[1].clone().into());
            for stream in TcpListener::bind("127.0.0.1:1421").unwrap().incoming() {
                let mut s = stream.unwrap();
                let mut r = BufReader::new(s.try_clone().unwrap());
                let (mut line, mut len, mut first, mut origin) = (String::new(), 0usize, String::new(), String::new());
                while r.read_line(&mut line).unwrap_or(0) > 2 {
                    if first.is_empty() { first = line.clone(); }
                    if let Some(v) = line.to_lowercase().strip_prefix("content-length:") { len = v.trim().parse().unwrap(); }
                    if let Some(v) = line.to_lowercase().strip_prefix("origin:") { origin = v.trim().to_owned(); }
                    line.clear();
                }
                // Any web page can reach this port; only the dev interface may use it.
                if !["http://localhost:1420", "http://127.0.0.1:1420"].contains(&origin.as_str()) {
                    let _ = write!(s, "HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                    continue;
                }
                let mut body = vec![0; len];
                r.read_exact(&mut body).unwrap();
                let out = if first.starts_with("POST") {
                    let v: Value = serde_json::from_slice(&body).unwrap();
                    match studio.call(v["method"].as_str().unwrap(), v["params"].clone()) { Ok(r) => json!({"ok": r}), Err(e) => json!({"err": format!("{e:#}")}) }
                } else { Value::Null }.to_string();
                let _ = write!(s, "HTTP/1.1 200 OK\r\nAccess-Control-Allow-Origin: {origin}\r\nAccess-Control-Allow-Headers: *\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{out}", out.len());
            }
        }
    }
}
