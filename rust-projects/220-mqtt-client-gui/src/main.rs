//! MQTT Client GUI — subset MQTT 3.1.1 manual di atas TCP:
//! CONNECT/CONNACK, SUBSCRIBE/SUBACK, PUBLISH (QoS 0), PINGREQ.
//! Contoh: mqtt-client-gui [--smoke]  (smoke: broker palsu lokal)

use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::Duration;
use tools_shared::{args, flag_value, has_flag};

fn encode_remaining_len(mut len: usize) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let mut digit = (len % 128) as u8;
        len /= 128;
        if len > 0 {
            digit |= 0x80;
        }
        out.push(digit);
        if len == 0 {
            break;
        }
    }
    out
}

fn encode_string(s: &str) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(&(s.len() as u16).to_be_bytes());
    out.extend_from_slice(s.as_bytes());
    out
}

fn packet(packet_type: u8, body: &[u8]) -> Vec<u8> {
    let mut out = vec![packet_type];
    out.extend_from_slice(&encode_remaining_len(body.len()));
    out.extend_from_slice(body);
    out
}

struct MqttConn {
    stream: TcpStream,
}

#[derive(Debug, Clone)]
struct InPacket {
    ptype: u8,
    body: Vec<u8>,
}

impl MqttConn {
    fn read_packet(&mut self) -> std::io::Result<InPacket> {
        let mut first = [0u8; 1];
        self.stream.read_exact(&mut first)?;
        let ptype = first[0] >> 4;
        // remaining length varint
        let mut multiplier = 1usize;
        let mut remaining = 0usize;
        loop {
            let mut b = [0u8; 1];
            self.stream.read_exact(&mut b)?;
            remaining += (b[0] & 0x7f) as usize * multiplier;
            multiplier *= 128;
            if b[0] & 0x80 == 0 {
                break;
            }
        }
        let mut body = vec![0u8; remaining];
        if remaining > 0 {
            self.stream.read_exact(&mut body)?;
        }
        Ok(InPacket { ptype, body })
    }
    fn connect(&mut self, client_id: &str) -> Result<(), String> {
        let mut body = encode_string("MQTT");
        body.push(4); // level 3.1.1
        body.push(0x02); // clean session
        body.extend_from_slice(&60u16.to_be_bytes()); // keepalive
        body.extend_from_slice(&encode_string(client_id));
        self.stream
            .write_all(&packet(0x10, &body))
            .map_err(|e| e.to_string())?;
        let resp = self.read_packet().map_err(|e| format!("baca CONNACK gagal: {e}"))?;
        if resp.ptype != 2 {
            return Err(format!("diharapkan CONNACK (2), dapat tipe {}", resp.ptype));
        }
        let rc = resp.body.get(1).copied().unwrap_or(255);
        if rc != 0 {
            return Err(format!("CONNACK menolak, return code {rc}"));
        }
        Ok(())
    }
    fn subscribe(&mut self, topic: &str, packet_id: u16) -> Result<(), String> {
        let mut body = packet_id.to_be_bytes().to_vec();
        body.extend_from_slice(&encode_string(topic));
        body.push(0); // QoS 0
        self.stream
            .write_all(&packet(0x82, &body))
            .map_err(|e| e.to_string())?;
        let resp = self.read_packet().map_err(|e| format!("baca SUBACK gagal: {e}"))?;
        if resp.ptype != 9 {
            return Err(format!("diharapkan SUBACK (9), dapat tipe {}", resp.ptype));
        }
        Ok(())
    }
    fn publish(&mut self, topic: &str, payload: &[u8]) -> Result<(), String> {
        let mut body = encode_string(topic);
        body.extend_from_slice(payload);
        self.stream
            .write_all(&packet(0x30, &body))
            .map_err(|e| e.to_string())
    }
    fn ping(&mut self) -> Result<(), String> {
        self.stream.write_all(&[0xC0, 0x00]).map_err(|e| e.to_string())
    }
}

fn parse_publish(body: &[u8]) -> Option<(String, String)> {
    if body.len() < 2 {
        return None;
    }
    let tlen = u16::from_be_bytes([body[0], body[1]]) as usize;
    if body.len() < 2 + tlen {
        return None;
    }
    let topic = String::from_utf8_lossy(&body[2..2 + tlen]).into_owned();
    let payload = String::from_utf8_lossy(&body[2 + tlen..]).into_owned();
    Some((topic, payload))
}

enum Cmd {
    Publish(String, String),
    Subscribe(String),
}

fn mqtt_worker(host: String, port: u16, client_id: String, cmd_rx: Receiver<Cmd>, ev_tx: Sender<String>) {
    let stream = match TcpStream::connect((host.as_str(), port)) {
        Ok(s) => s,
        Err(e) => {
            let _ = ev_tx.send(format!("[error] connect gagal: {e}"));
            return;
        }
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(150)));
    let mut conn = MqttConn { stream };
    if let Err(e) = conn.connect(&client_id) {
        let _ = ev_tx.send(format!("[error] {e}"));
        return;
    }
    let _ = ev_tx.send(format!("[terhubung] ke {host}:{port} sebagai {client_id}"));
    let mut packet_id: u16 = 1;
    let mut last_ping = std::time::Instant::now();
    loop {
        match cmd_rx.try_recv() {
            Ok(Cmd::Publish(topic, payload)) => {
                let _ = ev_tx.send(format!("[kirim] {topic} <- {payload}"));
                if conn.publish(&topic, payload.as_bytes()).is_err() {
                    break;
                }
            }
            Ok(Cmd::Subscribe(topic)) => {
                packet_id = packet_id.wrapping_add(1).max(1);
                let _ = ev_tx.send(format!("[subscribe] {topic}"));
                if conn.subscribe(&topic, packet_id).is_err() {
                    break;
                }
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => break,
            Err(_) => {}
        }
        if last_ping.elapsed() >= Duration::from_secs(30) {
            let _ = conn.ping();
            last_ping = std::time::Instant::now();
        }
        match conn.read_packet() {
            Ok(pkt) => match pkt.ptype {
                3 => {
                    if let Some((topic, payload)) = parse_publish(&pkt.body) {
                        let _ = ev_tx.send(format!("[pesan] {topic} <- {payload}"));
                    }
                }
                9 => {
                    let _ = ev_tx.send("[suback] langganan dikonfirmasi broker".into());
                }
                13 => {}
                _ => {
                    let _ = ev_tx.send(format!("[packet] tipe {}", pkt.ptype));
                }
            },
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
            Err(_) => {
                let _ = ev_tx.send("[selesai] koneksi berakhir".into());
                break;
            }
        }
    }
}

struct MqttApp {
    host: String,
    port: String,
    client_id: String,
    topic: String,
    payload: String,
    cmd_tx: Option<Sender<Cmd>>,
    ev_rx: Option<Receiver<String>>,
    log: Vec<String>,
    status: String,
}

impl MqttApp {
    fn connect(&mut self) {
        self.cmd_tx = None;
        let port: u16 = self.port.trim().parse().unwrap_or(1883);
        let client_id = if self.client_id.trim().is_empty() {
            "rust-batch10-client".to_string()
        } else {
            self.client_id.trim().to_string()
        };
        let (cmd_tx, cmd_rx) = channel::<Cmd>();
        let (ev_tx, ev_rx) = channel::<String>();
        let host = self.host.trim().to_string();
        std::thread::spawn(move || mqtt_worker(host, port, client_id, cmd_rx, ev_tx));
        self.cmd_tx = Some(cmd_tx);
        self.ev_rx = Some(ev_rx);
        self.status = "Menghubungkan ke broker…".into();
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

impl eframe::App for MqttApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain();
        if self.ev_rx.is_some() {
            ctx.request_repaint_after(Duration::from_millis(150));
        }
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("📶 MQTT Client");
                ui.add(egui::TextEdit::singleline(&mut self.host).desired_width(180.0).hint_text("broker host"));
                ui.add(egui::TextEdit::singleline(&mut self.port).desired_width(70.0).hint_text("1883"));
                ui.add(egui::TextEdit::singleline(&mut self.client_id).desired_width(180.0).hint_text("client id"));
                if ui.button("Hubungkan").clicked() {
                    self.connect();
                }
                if ui.button("Putuskan").clicked() {
                    self.cmd_tx = None;
                    self.ev_rx = None;
                    self.status = "Diputus.".into();
                }
            });
            ui.horizontal(|ui| {
                ui.label("Topik:");
                ui.add(egui::TextEdit::singleline(&mut self.topic).desired_width(280.0).hint_text("sensor/suhu"));
                if ui.button("Subscribe").clicked() {
                    match &self.cmd_tx {
                        Some(tx) => {
                            let _ = tx.send(Cmd::Subscribe(self.topic.clone()));
                        }
                        None => self.status = "Belum terhubung.".into(),
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label("Payload:");
                ui.add(egui::TextEdit::singleline(&mut self.payload).desired_width(380.0).hint_text("isi pesan…"));
                if ui.button("Publish").clicked() {
                    match &self.cmd_tx {
                        Some(tx) => {
                            let _ = tx.send(Cmd::Publish(self.topic.clone(), self.payload.clone()));
                        }
                        None => self.status = "Belum terhubung.".into(),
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
                    ui.label("Belum ada aktivitas. Hubungkan ke broker MQTT (TCP 1883) untuk mulai.");
                }
            });
        });
    }
}

fn smoke_broker() -> Result<String, String> {
    use std::net::TcpListener;
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let server = std::thread::spawn(move || -> Result<String, String> {
        let (stream, _) = listener.accept().map_err(|e| e.to_string())?;
        stream.set_read_timeout(Some(Duration::from_secs(5))).ok();
        let mut conn = MqttConn { stream };
        let connect_pkt = conn.read_packet().map_err(|e| e.to_string())?;
        if connect_pkt.ptype != 1 {
            return Err(format!("paket pertama bukan CONNECT: {}", connect_pkt.ptype));
        }
        conn.stream.write_all(&[0x20, 0x02, 0x00, 0x00]).map_err(|e| e.to_string())?;
        let mut seen = String::new();
        loop {
            let pkt = conn.read_packet().map_err(|e| e.to_string())?;
            match pkt.ptype {
                8 => {
                    let pid = [pkt.body[0], pkt.body[1]];
                    conn.stream
                        .write_all(&[0x90, 0x03, pid[0], pid[1], 0x00])
                        .map_err(|e| e.to_string())?;
                }
                3 => {
                    if let Some((topic, payload)) = parse_publish(&pkt.body) {
                        seen = format!("{topic}={payload}");
                        // kirim balik sebagai pesan broker
                        let mut body = encode_string(&topic);
                        body.extend_from_slice(format!("broker:{payload}").as_bytes());
                        conn.stream.write_all(&packet(0x30, &body)).map_err(|e| e.to_string())?;
                        break;
                    }
                }
                _ => {}
            }
        }
        Ok(seen)
    });
    let stream = TcpStream::connect(("127.0.0.1", port)).map_err(|e| e.to_string())?;
    stream.set_read_timeout(Some(Duration::from_secs(5))).ok();
    let mut conn = MqttConn { stream };
    conn.connect("smoke-client")?;
    conn.subscribe("uji/topik", 7)?;
    conn.publish("uji/topik", b"halo-mqtt")?;
    let echoed = conn.read_packet().map_err(|e| e.to_string())?;
    let server_seen = match server.join() {
        Ok(Ok(s)) => s,
        Ok(Err(e)) => return Err(e),
        Err(_) => return Err("thread broker panic".into()),
    };
    let (topic, payload) = parse_publish(&echoed.body).unwrap_or_default();
    if echoed.ptype == 3 && payload == "broker:halo-mqtt" && server_seen == "uji/topik=halo-mqtt" {
        Ok(format!("CONNECT/SUBACK/PUBLISH OK, broker membalas \"{payload}\" di {topic}"))
    } else {
        Err(format!("tak terduga: tipe {} topic={topic} payload={payload} server={server_seen}", echoed.ptype))
    }
}

fn main() {
    let a = args();
    let host = flag_value(&a, "--host").unwrap_or_else(|| "test.mosquitto.org".into());
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("mqtt-client-gui [--host broker] — klien MQTT 3.1.1 manual (TCP). --smoke: broker palsu lokal.");
        return;
    }
    if has_flag(&a, "--smoke") {
        match smoke_broker() {
            Ok(m) => println!("smoke: {m}"),
            Err(e) => println!("smoke: gagal: {e}"),
        }
        return;
    }
    let app = MqttApp {
        host,
        port: "1883".into(),
        client_id: "rust-batch10-client".into(),
        topic: "sensor/suhu".into(),
        payload: String::new(),
        cmd_tx: None,
        ev_rx: None,
        log: Vec::new(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1040.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native("MQTT Client", options, Box::new(move |_cc| Ok(Box::new(app))));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remaining_length_encoding() {
        assert_eq!(encode_remaining_len(0), vec![0]);
        assert_eq!(encode_remaining_len(127), vec![127]);
        assert_eq!(encode_remaining_len(128), vec![0x80, 0x01]);
        assert_eq!(encode_remaining_len(16384), vec![0x80, 0x80, 0x01]);
    }
}
