//! Recipe Manager GUI — koleksi resep dengan pencarian & CRUD (JSON).
//! Contoh: recipe-manager [--smoke]

use std::fs;
use tools_shared::json::{parse, JsonValue};
use tools_shared::{args, flag_value};

#[derive(Clone)]
struct Recipe {
    title: String,
    ingredients: String,
    steps: String,
    time_mins: i64,
}

fn load_recipes(file: &str) -> Vec<Recipe> {
    match fs::read_to_string(file) {
        Ok(text) => match parse(&text) {
            Ok(JsonValue::Arr(items)) => items
                .iter()
                .map(|it| Recipe {
                    title: it.get("title").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    ingredients: it.get("ingredients").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    steps: it.get("steps").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    time_mins: it.get("time_mins").and_then(|v| v.as_f64()).unwrap_or(0.0) as i64,
                })
                .collect(),
            _ => Vec::new(),
        },
        Err(_) => Vec::new(),
    }
}

fn save_recipes(file: &str, recipes: &[Recipe]) {
    let arr = JsonValue::Arr(
        recipes
            .iter()
            .map(|r| {
                JsonValue::Obj(vec![
                    ("title".into(), JsonValue::Str(r.title.clone())),
                    ("ingredients".into(), JsonValue::Str(r.ingredients.clone())),
                    ("steps".into(), JsonValue::Str(r.steps.clone())),
                    ("time_mins".into(), JsonValue::Num(r.time_mins as f64)),
                ])
            })
            .collect(),
    );
    let _ = fs::write(file, arr.to_pretty(0));
}

struct RecipesApp {
    file: String,
    recipes: Vec<Recipe>,
    selected: Option<usize>,
    search: String,
    f_title: String,
    f_ingredients: String,
    f_steps: String,
    f_time: String,
    status: String,
}

impl RecipesApp {
    fn sync_fields(&mut self) {
        match self.selected.and_then(|i| self.recipes.get(i)) {
            Some(r) => {
                self.f_title = r.title.clone();
                self.f_ingredients = r.ingredients.clone();
                self.f_steps = r.steps.clone();
                self.f_time = r.time_mins.to_string();
            }
            None => {
                self.f_title.clear();
                self.f_ingredients.clear();
                self.f_steps.clear();
                self.f_time = "30".into();
            }
        }
    }
    fn save_current(&mut self) {
        if self.f_title.trim().is_empty() {
            self.status = "Judul resep wajib diisi.".into();
            return;
        }
        let recipe = Recipe {
            title: self.f_title.trim().to_string(),
            ingredients: self.f_ingredients.clone(),
            steps: self.f_steps.clone(),
            time_mins: self.f_time.trim().parse().unwrap_or(0),
        };
        match self.selected {
            Some(i) if i < self.recipes.len() => {
                self.recipes[i] = recipe;
                self.status = "Resep diperbarui.".into();
            }
            _ => {
                self.recipes.push(recipe);
                self.selected = Some(self.recipes.len() - 1);
                self.status = "Resep ditambahkan.".into();
            }
        }
        save_recipes(&self.file, &self.recipes);
    }
    fn delete_selected(&mut self) {
        if let Some(i) = self.selected {
            if i < self.recipes.len() {
                let removed = self.recipes.remove(i);
                self.status = format!("Dihapus: {}", removed.title);
                self.selected = if self.recipes.is_empty() { None } else { Some(i.min(self.recipes.len() - 1)) };
                self.sync_fields();
                save_recipes(&self.file, &self.recipes);
            }
        }
    }
}

impl eframe::App for RecipesApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::SidePanel::left("list").default_width(300.0).show(ctx, |ui| {
            ui.heading("Resep");
            ui.horizontal(|ui| {
                ui.label("Cari:");
                ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(150.0));
            });
            let needle = self.search.to_ascii_lowercase();
            let mut clicked: Option<usize> = None;
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, r) in self.recipes.iter().enumerate() {
                    if !needle.is_empty()
                        && !r.title.to_ascii_lowercase().contains(&needle)
                        && !r.ingredients.to_ascii_lowercase().contains(&needle)
                    {
                        continue;
                    }
                    let label = format!("{} ({} mnt)", r.title, r.time_mins);
                    if ui.selectable_label(self.selected == Some(i), label).clicked() {
                        clicked = Some(i);
                    }
                }
                if self.recipes.is_empty() {
                    ui.label("Belum ada resep.");
                }
            });
            if let Some(i) = clicked {
                self.selected = Some(i);
                self.sync_fields();
            }
            if ui.button("＋ Resep baru").clicked() {
                self.selected = None;
                self.sync_fields();
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Detail resep");
            ui.label("Judul:");
            ui.add(egui::TextEdit::singleline(&mut self.f_title).desired_width(420.0));
            ui.horizontal(|ui| {
                ui.label("Waktu (menit):");
                ui.add(egui::TextEdit::singleline(&mut self.f_time).desired_width(80.0));
            });
            ui.label("Bahan-bahan (satu per baris):");
            ui.add(egui::TextEdit::multiline(&mut self.f_ingredients).desired_width(520.0).desired_rows(6));
            ui.label("Langkah-langkah:");
            ui.add(egui::TextEdit::multiline(&mut self.f_steps).desired_width(520.0).desired_rows(8));
            ui.horizontal(|ui| {
                if ui.button("💾 Simpan").clicked() {
                    self.save_current();
                }
                if ui.button("🗑 Hapus").clicked() {
                    self.delete_selected();
                }
            });
            ui.label(&self.status);
        });
    }
}

fn main() {
    let a = args();
    let file = flag_value(&a, "--file").unwrap_or_else(|| "recipes.json".into());
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("recipe-manager — koleksi resep GUI (JSON). --smoke untuk tes.");
        return;
    }
    let recipes = load_recipes(&file);
    if a.iter().any(|x| x == "--smoke") {
        println!("smoke: {} resep di {file}", recipes.len());
        return;
    }
    let mut app = RecipesApp {
        file,
        recipes,
        selected: None,
        search: String::new(),
        f_title: String::new(),
        f_ingredients: String::new(),
        f_steps: String::new(),
        f_time: "30".into(),
        status: String::new(),
    };
    if !app.recipes.is_empty() {
        app.selected = Some(0);
        app.sync_fields();
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([960.0, 640.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Recipe Manager",
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    );
}
