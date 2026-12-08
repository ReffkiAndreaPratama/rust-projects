//! Todo REST API — server HTTP mungil (std TcpListener) dengan CRUD JSON.
//! Data persisten di file JSON lokal.
//! Contoh: todo-rest-api --port 8080 --file api-todos.json
//! Endpoint:
//!   GET    /health
//!   GET    /todos
//!   POST   /todos          body: {"title":"...","done":false}
//!   PUT    /todos/<id>     body: {"title":"...","done":true}
//!   DELETE /todos/<id>

use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, flag_value, has_flag};

struct Api {
    file: String,
    todos: Vec<JsonValue>,
}

impl Api {
    fn load(file: &str) -> Self {
        let todos = match fs::read_to_string(file) {
            Ok(text) => match parse(&text) {
                Ok(JsonValue::Arr(items)) => items,
                _ => Vec::new(),
            },
            Err(_) => Vec::new(),
        };
        Api {
            file: file.to_string(),
            todos,
        }
    }
    fn save(&self) {
        let text = JsonValue::Arr(self.todos.clone()).to_pretty(0);
        let _ = fs::write(&self.file, text);
    }
    fn next_id(&self) -> i64 {
        self.todos
            .iter()
            .filter_map(|t| t.get("id").and_then(|v| v.as_f64()))
            .map(|n| n as i64)
            .max()
            .unwrap_or(0)
            + 1
    }
    fn find_index(&self, id: i64) -> Option<usize> {
        self.todos
            .iter()
            .position(|t| t.get("id").and_then(|v| v.as_f64()) == Some(id as f64))
    }
}

fn respond(stream: &mut TcpStream, status: u16, status_text: &str, body: &JsonValue) {
    let text = body.to_compact();
    let resp = format!(
        "HTTP/1.1 {status} {status_text}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        text.len(),
        text
    );
    let _ = stream.write_all(resp.as_bytes());
    let _ = stream.flush();
}

fn error_body(msg: &str) -> JsonValue {
    JsonValue::Obj(vec![(
        "error".to_string(),
        JsonValue::Str(msg.to_string()),
    )])
}

fn handle(mut stream: TcpStream, api: &mut Api) {
    let Ok(reader_stream) = stream.try_clone() else { return };
    let mut reader = BufReader::new(reader_stream);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).is_err() {
        return;
    }
    let parts: Vec<&str> = request_line.split_whitespace().collect();
    if parts.len() < 2 {
        respond(&mut stream, 400, "Bad Request", &error_body("request tidak valid"));
        return;
    }
    let method = parts[0].to_string();
    let raw_path = parts[1].to_string();

    let mut headers: HashMap<String, String> = HashMap::new();
    loop {
        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {
                if line == "\r\n" || line == "\n" {
                    break;
                }
                if let Some((k, v)) = line.split_once(':') {
                    headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
                }
            }
        }
    }
    let content_length: usize = headers
        .get("content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let mut body_bytes = vec![0u8; content_length];
    if content_length > 0 {
        let _ = reader.read_exact(&mut body_bytes);
    }
    let body_text = String::from_utf8_lossy(&body_bytes).into_owned();
    let path = raw_path.split('?').next().unwrap_or("/").to_string();

    if path == "/health" && method == "GET" {
        respond(
            &mut stream,
            200,
            "OK",
            &JsonValue::Obj(vec![(
                "status".to_string(),
                JsonValue::Str("ok".into()),
            )]),
        );
        return;
    }

    if path == "/todos" && method == "GET" {
        respond(
            &mut stream,
            200,
            "OK",
            &JsonValue::Arr(api.todos.clone()),
        );
        return;
    }

    if path == "/todos" && method == "POST" {
        let parsed = parse(&body_text);
        let title = parsed
            .as_ref()
            .ok()
            .and_then(|v| v.get("title"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if title.is_empty() {
            respond(&mut stream, 400, "Bad Request", &error_body("title wajib diisi"));
            return;
        }
        let done = parsed
            .as_ref()
            .ok()
            .and_then(|v| v.get("done"))
            .map(|v| matches!(v, JsonValue::Bool(true)))
            .unwrap_or(false);
        let item = JsonValue::Obj(vec![
            ("id".to_string(), JsonValue::Num(api.next_id() as f64)),
            ("title".to_string(), JsonValue::Str(title)),
            ("done".to_string(), JsonValue::Bool(done)),
        ]);
        api.todos.push(item.clone());
        api.save();
        respond(&mut stream, 201, "Created", &item);
        return;
    }

    if let Some(id_str) = path.strip_prefix("/todos/") {
        let Ok(id) = id_str.parse::<i64>() else {
            respond(&mut stream, 400, "Bad Request", &error_body("id harus angka"));
            return;
        };
        let Some(idx) = api.find_index(id) else {
            respond(&mut stream, 404, "Not Found", &error_body("todo tidak ditemukan"));
            return;
        };
        if method == "GET" {
            respond(&mut stream, 200, "OK", &api.todos[idx].clone());
            return;
        }
        if method == "PUT" {
            let parsed = parse(&body_text);
            if let Ok(v) = &parsed {
                let mut pairs: Vec<(String, JsonValue)> = match &api.todos[idx] {
                    JsonValue::Obj(p) => p.clone(),
                    _ => Vec::new(),
                };
                if let Some(t) = v.get("title").and_then(|x| x.as_str()) {
                    if let Some(slot) = pairs.iter_mut().find(|(k, _)| k == "title") {
                        slot.1 = JsonValue::Str(t.to_string());
                    } else {
                        pairs.push(("title".into(), JsonValue::Str(t.to_string())));
                    }
                }
                if let Some(d) = v.get("done") {
                    let bv = matches!(d, JsonValue::Bool(true));
                    if let Some(slot) = pairs.iter_mut().find(|(k, _)| k == "done") {
                        slot.1 = JsonValue::Bool(bv);
                    } else {
                        pairs.push(("done".into(), JsonValue::Bool(bv)));
                    }
                }
                api.todos[idx] = JsonValue::Obj(pairs);
                api.save();
            }
            respond(&mut stream, 200, "OK", &api.todos[idx].clone());
            return;
        }
        if method == "DELETE" {
            let removed = api.todos.remove(idx);
            api.save();
            let body = JsonValue::Obj(vec![
                ("deleted".to_string(), JsonValue::Bool(true)),
                ("item".to_string(), removed),
            ]);
            respond(&mut stream, 200, "OK", &body);
            return;
        }
    }

    respond(&mut stream, 404, "Not Found", &error_body("route tidak ditemukan"));
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("todo-rest-api — REST API CRUD todos (JSON)");
        println!("  --port N     port dengar (default 8080)");
        println!("  --file <f>   file data JSON (default api-todos.json)");
        println!("Endpoint: GET /health, GET /todos, POST /todos, GET|PUT|DELETE /todos/<id>");
        return;
    }
    let port: u16 = flag_value(&a, "--port")
        .and_then(|v| v.parse().ok())
        .unwrap_or(8080);
    let file = flag_value(&a, "--file").unwrap_or_else(|| "api-todos.json".into());
    let _ = Path::new(&file);

    let listener = match TcpListener::bind(("127.0.0.1", port)) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Gagal bind port {port}: {e}");
            return;
        }
    };
    let mut api = Api::load(&file);
    println!("Todo REST API dengar di http://127.0.0.1:{port} (data: {file}, Ctrl+C berhenti)");
    for stream in listener.incoming() {
        match stream {
            Ok(s) => handle(s, &mut api),
            Err(_) => continue,
        }
    }
}
