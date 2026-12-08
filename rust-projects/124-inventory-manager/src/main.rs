//! Inventory Manager GUI — stok barang dengan +/- stok, harga, nilai total.
//! Data JSON lokal. Contoh: inventory-manager [--smoke]

use std::fs;
use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, flag_value};

#[derive(Clone)]
struct Item {
    name: String,
    sku: String,
    qty: i64,
    price: f64,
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

fn load_items(file: &str) -> Vec<Item> {
    match fs::read_to_string(file) {
        Ok(text) => match parse(&text) {
            Ok(JsonValue::Arr(items)) => items
                .iter()
                .map(|it| Item {
                    name: it.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    sku: it.get("sku").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    qty: it.get("qty").and_then(|v| v.as_f64()).unwrap_or(0.0) as i64,
                    price: it.get("price").and_then(|v| v.as_f64()).unwrap_or(0.0),
                })
                .collect(),
            _ => Vec::new(),
        },
        Err(_) => Vec::new(),
    }
}

fn save_items(file: &str, items: &[Item]) {
    let arr = JsonValue::Arr(
        items
            .iter()
            .map(|it| {
                JsonValue::Obj(vec![
                    ("name".into(), JsonValue::Str(it.name.clone())),
                    ("sku".into(), JsonValue::Str(it.sku.clone())),
                    ("qty".into(), JsonValue::Num(it.qty as f64)),
                    ("price".into(), JsonValue::Num(it.price)),
                ])
            })
            .collect(),
    );
    let _ = fs::write(file, arr.to_pretty(0));
}

struct InvApp {
    file: String,
    items: Vec<Item>,
    f_name: String,
    f_sku: String,
    f_qty: String,
    f_price: String,
    status: String,
}

impl InvApp {
    fn add_item(&mut self) {
        if self.f_name.trim().is_empty() {
            self.status = "Nama barang wajib diisi.".into();
            return;
        }
        let qty: i64 = self.f_qty.trim().parse().unwrap_or(0);
        let price: f64 = self
            .f_price
            .trim()
            .replace('.', "")
            .replace(',', ".")
            .parse()
            .unwrap_or(0.0);
        self.items.push(Item {
            name: self.f_name.trim().to_string(),
            sku: self.f_sku.trim().to_string(),
            qty,
            price,
        });
        save_items(&self.file, &self.items);
        self.status = format!("{} ditambahkan.", self.f_name.trim());
        self.f_name.clear();
        self.f_sku.clear();
        self.f_qty.clear();
        self.f_price.clear();
    }
}

impl eframe::App for InvApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let total_value: f64 = self.items.iter().map(|i| i.qty as f64 * i.price).sum();
        let total_units: i64 = self.items.iter().map(|i| i.qty).sum();
        let low_count = self.items.iter().filter(|i| i.qty <= 5).count();

        egui::TopBottomPanel::top("bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Inventory Manager");
                ui.label(format!(
                    "{} jenis barang · {total_units} unit · nilai {} · menipis {low_count}",
                    self.items.len(),
                    rupiah(total_value)
                ));
            });
            ui.label(&self.status);
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                egui::Grid::new("items").striped(true).show(ui, |ui| {
                    for h in ["Nama", "SKU", "Stok", "Harga", "Nilai", ""] {
                        ui.label(egui::RichText::new(h).strong());
                    }
                    ui.end_row();
                    let mut delete_idx: Option<usize> = None;
                    let mut changed = false;
                    for (i, item) in self.items.clone().iter().enumerate() {
                        let low = item.qty <= 5;
                        let name_label = if low {
                            egui::RichText::new(format!("{} ⚠", item.name)).color(egui::Color32::RED)
                        } else {
                            egui::RichText::new(&item.name)
                        };
                        ui.label(name_label);
                        ui.label(&item.sku);
                        ui.horizontal(|ui| {
                            if ui.small_button("➖").clicked() && self.items[i].qty > 0 {
                                self.items[i].qty -= 1;
                                changed = true;
                            }
                            ui.label(self.items[i].qty.to_string());
                            if ui.small_button("➕").clicked() {
                                self.items[i].qty += 1;
                                changed = true;
                            }
                        });
                        let mut price = self.items[i].price;
                        if ui.add(egui::DragValue::new(&mut price).speed(100.0)).changed() {
                            self.items[i].price = price;
                            changed = true;
                        }
                        ui.label(rupiah(item.qty as f64 * item.price));
                        if ui.small_button("🗑").clicked() {
                            delete_idx = Some(i);
                        }
                        ui.end_row();
                    }
                    if let Some(i) = delete_idx {
                        if i < self.items.len() {
                            self.items.remove(i);
                            changed = true;
                        }
                    }
                    if changed {
                        save_items(&self.file, &self.items);
                    }
                });
                if self.items.is_empty() {
                    ui.label("Belum ada barang. Tambah lewat formulir di bawah.");
                }
            });
            ui.separator();
            ui.heading("Tambah barang");
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.f_name).desired_width(170.0).hint_text("nama"));
                ui.add(egui::TextEdit::singleline(&mut self.f_sku).desired_width(110.0).hint_text("sku"));
                ui.add(egui::TextEdit::singleline(&mut self.f_qty).desired_width(80.0).hint_text("qty"));
                ui.add(egui::TextEdit::singleline(&mut self.f_price).desired_width(120.0).hint_text("harga Rp"));
                if ui.button("＋ Tambah").clicked() {
                    self.add_item();
                }
            });
        });
    }
}

fn main() {
    let a = args();
    let file = flag_value(&a, "--file").unwrap_or_else(|| "inventory.json".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("inventory-manager — stok barang GUI (JSON). --smoke untuk tes.");
        return;
    }
    let items = load_items(&file);
    if a.iter().any(|x| x == "--smoke") {
        let value: f64 = items.iter().map(|i| i.qty as f64 * i.price).sum();
        println!("smoke: {} jenis barang di {file}, nilai {}", items.len(), rupiah(value));
        return;
    }
    let app = InvApp {
        file,
        items,
        f_name: String::new(),
        f_sku: String::new(),
        f_qty: String::new(),
        f_price: String::new(),
        status: String::new(),
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([960.0, 620.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Inventory Manager",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
