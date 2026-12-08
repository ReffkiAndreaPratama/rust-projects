//! WebSocket Client GUI (ws://) — implementasi RFC6455 manual di atas TCP:
//! handshake, frame text/ping/pong/close terfragmentasi, masking klien.
//! CATATAN: hanya ws:// plaintext (wss:// TLS belum didukung).
//! Contoh: websocket-client-gui [--smoke]  (smoke: server echo WebSocket lokal)

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Duration;
use tools_shared::{args, flag_value, has_flag, Rng};

// ---------------------------------------------------------------- SHA-1
fn sha1(input: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
    let bit_len = (input.len() as u64) * 8;
    let mut msg = input.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap());
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
        for i in 0..80 {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999u32),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDC),
                _ => (b ^ c ^ d, 0xCA62C1D6),
            };
            let tmp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(w[i]);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = tmp;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    let mut out = [0u8; 20];
    for (i, v) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&v.to_be_bytes());
    }
    out
}

fn b64_encode(data: &[u8]) -> String {
    const ALPH: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(ALPH[(n >> 18) as usize & 63] as char);
        out.push(ALPH[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { ALPH[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { ALPH[n as usize & 63] as char } else { '=' });
    }
    out
}

fn ws_accept_key(client_key: &str) -> String {
    let mut material = client_key.to_string();
    material.push_str("258EAFA5-E914-47DA-95CA-C5AB0DC85B11");
    b64_encode(&sha1(material.as_bytes()))
}

// ---------------------------------------------------------------- koneksi
struct Conn {
    stream: TcpStream,
    buf: Vec<u8>,
    pos: usize,
}

impl Conn {
    fn fill(&mut self) -> std::io::Result<bool> {
        let mut tmp = [0u8; 4096];
        let n = self.stream.read(&mut tmp)?;
        if n == 0 {
            return Ok(false);
        }
        if self.pos > 0 {
            self.buf.drain(..self.pos);
            self.pos = 0;
        }
        self.buf.extend_from_slice(&tmp[..n]);
        Ok(true)
    }
    fn read_exact(&mut self, out: &mut [u8]) -> std::io::Result<()> {
        let mut filled = 0usize;
        while filled < out.len() {
            if self.pos >= self.buf.len() {
                if !self.fill()? {
                    return Err(std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "EOF"));
                }
            }
            let avail = self.buf.len() - self.pos;
            let take = avail.min(out.len() - filled);
            out[filled..filled + take].copy_from_slice(&self.buf[self.pos..self.pos + take]);
            self.pos += take;
            filled += take;
        }
        Ok(())
    }
    fn read_line_crlf(&mut self) -> std::io::Result<String> {
        let mut line = Vec::new();
        loop {
            let mut b = [0u8; 1];
            self.read_exact(&mut b)?;
            line.push(b[0]);
            if line.len() >= 2 && &line[line.len() - 2..] == b"\r\n" {
                break;
            }
            if line.len() > 16384 {
                break;
            }
        }
        Ok(String::from_utf8_lossy(&line).into_owned())
    }
    fn write_all(&mut self, bytes: &[u8]) -> std::io::Result<()> {
        self.stream.write_all(bytes)?;
        self.stream.flush()
    }
}

struct Frame {
    fin: bool,
    opcode: u8,
    payload: Vec<u8>,
}

fn read_frame(conn: &mut Conn) -> std::io::Result<Frame> {
    let mut head = [0u8; 2];
    conn.read_exact(&mut head)?;
    let fin = head[0] & 0x80 != 0;
    let opcode = head[0] & 0x0f;
    let masked = head[1] & 0x80 != 0;
    let mut len = (head[1] & 0x7f) as u64;
    if len == 126 {
        let mut b = [0u8; 2];
        conn.read_exact(&mut b)?;
        len = u16::from_be_bytes(b) as u64;
    } else if len == 127 {
        let mut b = [0u8; 8];
        conn.read_exact(&mut b)?;
        len = u64::from_be_bytes(b);
    }
    let mut mask_key = [0u8; 4];
    if masked {
        conn.read_exact(&mut mask_key)?;
    }
    let mut payload = vec![0u8; len as usize];
    if len > 0 {
        conn.read_exact(&mut payload)?;
    }
    if masked {
        for (i, byte) in payload.iter_mut().enumerate() {
            *byte ^= mask_key[i % 4];
        }
    }
    Ok(Frame { fin, opcode, payload })
}

fn write_frame(conn: &mut Conn, opcode: u8, payload: &[u8], mask: bool, rng: &mut Rng) -> std::io::Result<()> {
    let mut frame: Vec<u8> = Vec::new();
    frame.push(0x80 | opcode);
    let mask_bit = if mask { 0x80u8 } else { 0 };
    let len = payload.len() as u64;
    if len < 126 {
        frame.push(mask_bit | len as u8);
    } else if len <= 0xFFFF {
        frame.push(mask_bit | 126);
        frame.extend_from_slice(&(len as u16).to_be_bytes());
    } else {
        frame.push(mask_bit | 127);
        frame.extend_from_slice(&len.to_be_bytes());
    }
    if mask {
        let key = rng.next_u64().to_be_bytes();
        let key4: [u8; 4] = [key[0], key[1], key[2], key[3]];
        frame.extend_from_slice(&key4);
        for (i, b) in payload.iter().enumerate() {
            frame.push(b ^ key4[i % 4]);
        }
    } else {
        frame.extend_from_slice(payload);
    }
    conn.write_all(&frame)
}

fn parse_ws_url(url: &str) -> Result<(String, u16, String), String> {
    let url = url.trim();
    let rest = url
        .strip_prefix("ws://")
        .ok_or_else(|| "hanya ws:// yang didukung (wss:// TLS belum)".to_string())?;
    let (hostport, path) = match rest.find('/') {
        Some(i) => (&rest[..i], rest[i..].to_string()),
        None => (rest, "/".to_string()),
    };
    let (host, port) = match hostport.rsplit_once(':') {
        Some((h, p)) => (h.to_string(), p.parse::<u16>().map_err(|_| "port tidak valid".to_string())?),
        None => (hostport.to_string(), 80),
    };
    Ok((host, port, if path.is_empty() { "/".into() } else { path }))
}

fn client_handshake(conn: &mut Conn, host: &str, port: u16, path: &str) -> Result<String, String> {
    let mut rng = Rng::from_system();
    let raw_key: Vec<u8> = (0..16).map(|_| (rng.next_u64() % 256) as u8).collect();
    let key = b64_encode(&raw_key);
    let host_hdr = if port == 80 {
        host.to_string()
    } else {
        format!("{host}:{port}")
    };
    let req = format!(
        "GET {path} HTTP/1.1\r\nHost: {host_hdr}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n"
    );
    conn.write_all(req.as_bytes()).map_err(|e| e.to_string())?;
    let status = conn.read_line_crlf().map_err(|e| e.to_string())?;
    if !status.contains("101") {
        return Err(format!("handshake ditolak: {}", status.trim()));
    }
    loop {
        let line = conn.read_line_crlf().map_err(|e| e.to_string())?;
        if line == "\r\n" {
            break;
        }
    }
    Ok(key)
}

// ---------------------------------------------------------------- thread GUI
enum Cmd {
    Send(String),
}

fn ws_worker(url: String, cmd_rx: Receiver<Cmd>, ev_tx: Sender<String>) {
    let (host, port, path) = match parse_ws_url(&url) {
        Ok(v) => v,
        Err(e) => {
            let _ = ev_tx.send(format!("[error] {e}"));
            return;
        }
    };
    let stream = match TcpStream::connect((host.as_str(), port)) {
        Ok(s) => s,
        Err(e) => {
            let _ = ev_tx.send(format!("[error] connect gagal: {e}"));
            return;
        }
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(120)));
    let _ = stream.set_nodelay(true);
    let mut conn = Conn { stream, buf: Vec::new(), pos: 0 };
    if let Err(e) = client_handshake(&mut conn, &host, port, &path) {
        let _ = ev_tx.send(format!("[error] handshake: {e}"));
        return;
    }
    let _ = ev_tx.send(format!("[terhubung] {url}"));
    let mut rng = Rng::from_system();
    let mut fragmented: Vec<u8> = Vec::new();
    loop {
        match cmd_rx.try_recv() {
            Ok(Cmd::Send(text)) => {
                let _ = ev_tx.send(format!("[kirim] {text}"));
                if write_frame(&mut conn, 1, text.as_bytes(), true, &mut rng).is_err() {
                    let _ = ev_tx.send("[error] gagal mengirim".into());
                    break;
                }
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => break,
            Err(_) => {}
        }
        match read_frame(&mut conn) {
            Ok(frame) => match frame.opcode {
                1 | 2 | 0 => {
                    fragmented.extend_from_slice(&frame.payload);
                    if frame.fin {
                        let text = String::from_utf8_lossy(&fragmented).into_owned();
                        let _ = ev_tx.send(format!("[pesan] {text}"));
                        fragmented.clear();
                    }
                }
                8 => {
                    let _ = ev_tx.send("[tutup] server menutup koneksi".into());
                    break;
                }
                9 => {
                    let _ = write_frame(&mut conn, 10, &frame.payload, true, &mut rng);
                }
                10 => {}
                _ => {}
            },
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
            Err(_) => {
                let _ = ev_tx.send("[selesai] koneksi berakhir".into());
                break;
            }
        }
    }
}

struct WsApp {
    url: String,
    message: String,
    cmd_tx: Option<Sender<Cmd>>,
    ev_rx: Option<Receiver<String>>,
    log: Vec<String>,
    status: String,
}

impl WsApp {
    fn connect(&mut self) {
        self.disconnect();
        let (cmd_tx, cmd_rx) = channel::<Cmd>();
        let (ev_tx, ev_rx) = channel::<String>();
        let url = self.url.trim().to_string();
        std::thread::spawn(move || ws_worker(url, cmd_rx, ev_tx));
        self.cmd_tx = Some(cmd_tx);
        self.ev_rx = Some(ev_rx);
        self.status = "Menghubungkan…".into();
    }
    fn disconnect(&mut self) {
        self.cmd_tx = None;
        self.ev_rx = None;
    }
    fn drain(&mut self) {
        let Some(rx) = &self.ev_rx else { return };
        loop {
            match rx.try_recv() {
                Ok(m) => {
                    self.log.push(m);
                    if self.log.len() > 1000 {
                        let cut = self.log.len() - 500;
                        self.log.drain(..cut);
                    }
                }
                Err(_) => break,
            }
        }
    }
}

impl eframe::App for WsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain();
        if self.ev_rx.is_some() {
            ctx.request_repaint_after(Duration::from_millis(150));
        }
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("🔌 WebSocket Client (ws://)");
                ui.add(egui::TextEdit::singleline(&mut self.url).desired_width(380.0).hint_text("ws://localhost:9001/chat"));
                if ui.button("Hubungkan").clicked() {
                    self.connect();
                }
                if ui.button("Putuskan").clicked() {
                    self.disconnect();
                    self.status = "Diputus.".into();
                }
            });
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.message).desired_width(520.0).hint_text("Pesan teks…"));
                if ui.button("Kirim").clicked() {
                    if let Some(tx) = &self.cmd_tx {
                        let _ = tx.send(Cmd::Send(self.message.clone()));
                    } else {
                        self.status = "Belum terhubung.".into();
                    }
                }
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
                for line in &self.log {
                    ui.label(egui::RichText::new(line).monospace());
                }
                if self.log.is_empty() {
                    ui.label("Belum ada aktivitas. Hubungkan ke server WebSocket ws:// untuk mulai.");
                }
            });
        });
    }
}

fn smoke_echo() -> Result<String, String> {
    use std::net::TcpListener;
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let server = std::thread::spawn(move || -> Result<String, String> {
        let (stream, _) = listener.accept().map_err(|e| e.to_string())?;
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        let mut conn = Conn { stream, buf: Vec::new(), pos: 0 };
        let mut client_key = String::new();
        loop {
            let line = conn.read_line_crlf().map_err(|e| e.to_string())?;
            if line.to_ascii_lowercase().starts_with("sec-websocket-key:") {
                client_key = line.split(':').nth(1).unwrap_or("").trim().to_string();
            }
            if line == "\r\n" {
                break;
            }
        }
        let accept = ws_accept_key(&client_key);
        let resp = format!(
            "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
        );
        conn.write_all(resp.as_bytes()).map_err(|e| e.to_string())?;
        let frame = read_frame(&mut conn).map_err(|e| e.to_string())?;
        let text = String::from_utf8_lossy(&frame.payload).into_owned();
        let mut rng = Rng::new(1);
        write_frame(&mut conn, 1, format!("echo:{text}").as_bytes(), false, &mut rng).map_err(|e| e.to_string())?;
        std::thread::sleep(Duration::from_millis(100));
        Ok(text)
    });
    let stream = TcpStream::connect(("127.0.0.1", port)).map_err(|e| e.to_string())?;
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok();
    let mut conn = Conn { stream, buf: Vec::new(), pos: 0 };
    client_handshake(&mut conn, "127.0.0.1", port, "/").map_err(|e| format!("handshake: {e}"))?;
    let mut rng = Rng::new(7);
    write_frame(&mut conn, 1, b"halo-ws", true, &mut rng).map_err(|e| e.to_string())?;
    let frame = read_frame(&mut conn).map_err(|e| e.to_string())?;
    let echoed = String::from_utf8_lossy(&frame.payload).into_owned();
    let received = match server.join() {
        Ok(Ok(s)) => s,
        Ok(Err(e)) => return Err(e),
        Err(_) => return Err("thread server panic".into()),
    };
    if echoed == "echo:halo-ws" && received == "halo-ws" {
        Ok(format!("handshake + echo OK (\"{echoed}\")"))
    } else {
        Err(format!("tak terduga: echoed={echoed:?} received={received:?}"))
    }
}

fn main() {
    let a = args();
    let url = flag_value(&a, "--url")
        .or_else(|| a.iter().find(|w| !w.starts_with('-')).cloned())
        .unwrap_or_else(|| "ws://127.0.0.1:9001".into());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("websocket-client-gui [ws://url] — klien WebSocket ws:// manual. --smoke: server echo lokal.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match smoke_echo() {
            Ok(m) => println!("smoke: {m}"),
            Err(e) => println!("smoke: gagal: {e}"),
        }
        return;
    }
    let app = WsApp {
        url,
        message: String::new(),
        cmd_tx: None,
        ev_rx: None,
        log: Vec::new(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1040.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("WebSocket Client", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha1_and_accept_known() {
        // vektor uji RFC 3174 untuk "abc"
        let digest = sha1(b"abc");
        let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(hex, "a9993e364706816aba3e25717850c26c9cd0d89d");
        // contoh RFC 6455
        assert_eq!(
            ws_accept_key("dGhlIHNhbXBsZSBub25jZQ=="),
            "s3pPLMBiTxaQ9kYGzzhZRbK+xOo="
        );
    }
}
