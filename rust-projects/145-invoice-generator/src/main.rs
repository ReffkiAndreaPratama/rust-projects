//! Invoice Generator GUI — buat invoice: item, pajak, total, ekspor TXT/JSON.
//! Contoh: invoice-generator [--smoke]

use std::fs;
use std::path::Path;
use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, flag_value, today_string};

#[derive(Clone)]
struct LineItem {
    desc: String,
    qty: f64,
    price: f64,
}

#[derive(Clone)]
struct Invoice {
    number: String,
    client: String,
    date: String,
    items: Vec<LineItem>,
    tax_pct: f64,
    notes: String,
}

impl Invoice {
    fn subtotal(&self) -> f64 {
        self.items.iter().map(|i| i.qty * i.price).sum()
    }
    fn tax(&self) -> f64 {
        self.subtotal() * self.tax_pct / 100.0
    }
    fn total(&self) -> f64 {
        self.subtotal() + self.tax()
    }
    fn to_json(&self) -> JsonValue {
        JsonValue::Obj(vec![
            ("number".into(), JsonValue::Str(self.number.clone())),
            ("client".into(), JsonValue::Str(self.client.clone())),
            ("date".into(), JsonValue::Str(self.date.clone())),
            ("tax_pct".into(), JsonValue::Num(self.tax_pct)),
            ("notes".into(), JsonValue::Str(self.notes.clone())),
            (
                "items".into(),
                JsonValue::Arr(
                    self.items
                        .iter()
                        .map(|i| {
                            JsonValue::Obj(vec![
                                ("desc".into(), JsonValue::Str(i.desc.clone())),
                                ("qty".into(), JsonValue::Num(i.qty)),
                                ("price".into(), JsonValue::Num(i.price)),
                            ])
                        })
                        .collect(),
                ),
            ),
        ])
    }
    fn from_json(v: &JsonValue) -> Self {
        let items = match v.get("items") {
            Some(JsonValue::Arr(arr)) => arr
                .iter()
                .map(|it| LineItem {
                    desc: it.get("desc").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                    qty: it.get("qty").and_then(|x| x.as_f64()).unwrap_or(0.0),
                    price: it.get("price").and_then(|x| x.as_f64()).unwrap_or(0.0),
                })
                .collect(),
            _ => Vec::new(),
        };
        Invoice {
            number: v.get("number").and_then(|x| x.as_str()).unwrap_or("INV-001").to_string(),
            client: v.get("client").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            date: v.get("date").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            items,
            tax_pct: v.get("tax_pct").and_then(|x| x.as_f64()).unwrap_or(11.0),
            notes: v.get("notes").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        }
    }
    fn to_text(&self) -> String {
        let mut s = String::new();
        s.push_str(&format!("INVOICE {}\n", self.number));
        s.push_str(&format!("Tanggal : {}\n", self.date));
        s.push_str(&format!("Klien   : {}\n", self.client));
        s.push_str(&"=".repeat(52));
        s.push('\n');
        s.push_str(&format!("{:} {:>6} {:>14} {:>14}\n", "Deskripsi", "Qty", "Harga", "Jumlah"));
        for it in &self.items {
            s.push_str(&format!(
                "{:<28} {:>6} {:>14} {:>14}\n",
                it.desc,
                trim_num(it.qty),
                rupiah(it.price),
                rupiah(it.qty * it.price)
            ));
        }
        s.push_str(&"-".repeat(52));
        s.push('\n');
        s.push_str(&format!("Subtotal : {}\n", rupiah(self.subtotal())));
        s.push_str(&format!("Pajak {:.0}% : {}\n", self.tax_pct, rupiah(self.tax())));
        s.push_str(&format!("TOTAL    : {}\n", rupiah(self.total())));
        if !self.notes.is_empty() {
            s.push_str(&format!("\nCatatan: {}\n", self.notes));
        }
        s
    }
}

fn trim_num(v: f64) -> String {
    if v == v.trunc() {
        format!("{}", v as i64)
    } else {
        format!("{v}")
    }
}

fn rupiah(n: f64) -> String {
    let sign = if n < 0.0 { "-" } else { "" };
    let v = n.abs().round() as i64;
    let digits = v.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    format!("Rp{sign}{out}")
}

struct InvoiceApp {
    file: String,
    invoice: Invoice,
    f_desc: String,
    f_qty: String,
    f_price: String,
    status: String,
}

impl InvoiceApp {
    fn add_item(&mut self) {
        let qty: f64 = self.f_qty.trim().parse().unwrap_or(0.0);
        let price: f64 = self
            .f_price
            .trim()
            .replace('.', "")
            .replace(',', ".")
            .parse()
            .unwrap_or(0.0);
        if self.f_desc.trim().is_empty() || qty <= 0.0 {
            self.status = "Deskripsi dan qty (>0) wajib diisi.".into();
            return;
        }
        self.invoice.items.push(LineItem {
            desc: self.f_desc.trim().to_string(),
            qty,
            price,
        });
        self.f_desc.clear();
        self.f_qty.clear();
        self.f_price.clear();
        self.status = "Item ditambahkan.".into();
    }
    fn save_json(&mut self) {
        match fs::write(&self.file, self.invoice.to_json().to_pretty(0)) {
            Ok(()) => self.status = format!("Invoice tersimpan ke {}", self.file),
            Err(e) => self.status = format!("Gagal menyimpan: {e}"),
        }
    }
    fn export_txt(&mut self) {
        let txt_path = {
            let p = Path::new(&self.file);
            let stem = p.file_stem().unwrap_or_default().to_string_lossy();
            format!("{stem}.txt")
        };
        match fs::write(&txt_path, self.invoice.to_text()) {
            Ok(()) => self.status = format!("Teks invoice diekspor ke {txt_path}."),
            Err(e) => self.status = format!("Gagal ekspor: {e}"),
        }
    }
}

impl eframe::App for InvoiceApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Nomor:");
                ui.add(egui::TextEdit::singleline(&mut self.invoice.number).desired_width(110.0));
                ui.label("Klien:");
                ui.add(egui::TextEdit::singleline(&mut self.invoice.client).desired_width(200.0));
                ui.label("Tanggal:");
                ui.add(egui::TextEdit::singleline(&mut self.invoice.date).desired_width(110.0));
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("items").striped(true).show(ui, |ui| {
                    for h in ["Deskripsi", "Qty", "Harga", "Jumlah", ""] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    let mut delete_idx: Option<usize> = None;
                    let snapshot = self.invoice.items.clone();
                    for (i, item) in snapshot.iter().enumerate() {
                        ui.label(&item.desc);
                        let mut qty = self.invoice.items[i].qty;
                        if ui.add(egui::DragValue::new(&mut qty).speed(0.1)).changed() {
                            self.invoice.items[i].qty = qty.clamp(0.0, 1e9);
                        }
                        let mut price = self.invoice.items[i].price;
                        if ui.add(egui::DragValue::new(&mut price).speed(1000.0)).changed() {
                            self.invoice.items[i].price = price.clamp(0.0, 1e12);
                        }
                        ui.label(rupiah(item.qty * item.price));
                        if ui.small_button("🗑").clicked() {
                            delete_idx = Some(i);
                        }
                        ui.end_row();
                    }
                    if let Some(i) = delete_idx {
                        if i < self.invoice.items.len() {
                            self.invoice.items.remove(i);
                        }
                    }
                });
                if self.invoice.items.is_empty() {
                    ui.label("Belum ada item. Tambah lewat formulir di bawah.");
                }
            });
            ui.separator();
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.f_desc).desired_width(200.0).hint_text("deskripsi"));
                ui.add(egui::TextEdit::singleline(&mut self.f_qty).desired_width(70.0).hint_text("qty"));
                ui.add(egui::TextEdit::singleline(&mut self.f_price).desired_width(130.0).hint_text("harga Rp"));
                if ui.button("＋ Item").clicked() {
                    self.add_item();
                }
            });
            ui.separator();
            ui.add(egui::Slider::new(&mut self.invoice.tax_pct, 0.0..=30.0).text("Pajak %"));
            ui.label(format!("Subtotal: {}", rupiah(self.invoice.subtotal())));
            ui.label(format!("Pajak: {}", rupiah(self.invoice.tax())));
            ui.label(
                egui::RichText::new(format!("TOTAL: {}", rupiah(self.invoice.total())))
                    .size(22.0)
                    .strong(),
            );
            ui.label("Catatan:");
            ui.add(egui::TextEdit::multiline(&mut self.invoice.notes).desired_width(520.0).desired_rows(2));
            ui.horizontal(|ui| {
                if ui.button("💾 Simpan JSON").clicked() {
                    self.save_json();
                }
                if ui.button("📄 Ekspor TXT").clicked() {
                    self.export_txt();
                }
            });
        });
    }
}

fn load_invoice(file: &str) -> Invoice {
    match fs::read_to_string(file) {
        Ok(text) => match parse(&text) {
            Ok(v) => Invoice::from_json(&v),
            Err(_) => Invoice {
                number: "INV-001".into(),
                client: String::new(),
                date: today_string(),
                items: Vec::new(),
                tax_pct: 11.0,
                notes: String::new(),
            },
        },
        Err(_) => Invoice {
            number: "INV-001".into(),
            client: String::new(),
            date: today_string(),
            items: Vec::new(),
            tax_pct: 11.0,
            notes: String::new(),
        },
    }
}

fn main() {
    let a = args();
    let file = flag_value(&a, "--file").unwrap_or_else(|| "invoice.json".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("invoice-generator — buat invoice GUI (item, pajak, ekspor TXT/JSON). --smoke untuk tes.");
        return;
    }
    let invoice = load_invoice(&file);
    if a.iter().any(|x| x == "--smoke") {
        println!(
            "smoke: {} item, subtotal {}, total {}",
            invoice.items.len(),
            rupiah(invoice.subtotal()),
            rupiah(invoice.total())
        );
        return;
    }
    let app = InvoiceApp {
        file,
        invoice,
        f_desc: String::new(),
        f_qty: String::new(),
        f_price: String::new(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([960.0, 680.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Invoice Generator",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
