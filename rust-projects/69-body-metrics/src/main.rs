//! Body Metrics — BMI, BMR (Mifflin-St Jeor), TDEE, dan rentang berat ideal.
//! Contoh: body-metrics bmi 65 1.70
//!         body-metrics bmr 65 170 25 m
//!         body-metrics tdee 65 170 25 f --activity sedang
//!         body-metrics ideal 170

use tools_shared::{args, flag_value, has_flag};

fn parse_height_m(s: &str) -> Option<f64> {
    let v: f64 = s.parse().ok()?;
    Some(if v > 3.0 { v / 100.0 } else { v })
}

fn activity_factor(a: &[String]) -> f64 {
    match flag_value(a, "--activity") {
        Some(v) => match v.to_ascii_lowercase().as_str() {
            "santai" | "sedentary" => 1.2,
            "ringan" | "light" => 1.375,
            "sedang" | "moderate" => 1.55,
            "berat" | "active" => 1.725,
            "atlet" | "athlete" => 1.9,
            other => other.parse().unwrap_or(1.55),
        },
        None => 1.55,
    }
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("body-metrics — BMI, BMR, TDEE, berat ideal");
        println!("  body-metrics bmi <kg> <tinggi (m atau cm)>");
        println!("  body-metrics bmr <kg> <cm> <umur> <m|f>");
        println!("  body-metrics tdee <kg> <cm> <umur> <m|f> [--activity santai|ringan|sedang|berat|atlet]");
        println!("  body-metrics ideal <cm>   rentang berat ideal (BMI 18.5–24.9)");
        return;
    }
    let cmd = a.first().map(|s| s.as_str()).unwrap_or("");
    let num = |i: usize| a.get(i).and_then(|s| s.parse::<f64>().ok());
    match cmd {
        "bmi" => {
            let (Some(kg), Some(h)) = (num(1), a.get(2).and_then(|s| parse_height_m(s))) else {
                println!("Contoh: body-metrics bmi 65 1.70");
                return;
            };
            let bmi = kg / (h * h);
            let cat = if bmi < 18.5 {
                "kurang berat"
            } else if bmi < 25.0 {
                "normal/sehat"
            } else if bmi < 30.0 {
                "kelebihan berat"
            } else {
                "obesitas"
            };
            println!("BMI: {bmi:.1} ({cat}) untuk {kg} kg / {h} m");
        }
        "bmr" | "tdee" => {
            let (Some(kg), Some(cm), Some(age)) = (num(1), num(2), num(3)) else {
                println!("Contoh: body-metrics bmr 65 170 25 m");
                return;
            };
            let sex = a.get(4).map(|s| s.to_ascii_lowercase()).unwrap_or_default();
            let bmr = if sex == "f" || sex == "female" || sex == "wanita" {
                10.0 * kg + 6.25 * cm - 5.0 * age - 161.0
            } else {
                10.0 * kg + 6.25 * cm - 5.0 * age + 5.0
            };
            println!("BMR (kalori basal/hari): {:.0} kkal", bmr.round());
            if cmd == "tdee" {
                let f = activity_factor(&a);
                println!(
                    "TDEE (dengan aktivitas x{f}): {:.0} kkal/hari",
                    (bmr * f).round()
                );
                println!(
                    "Untuk turun berat ~0.5kg/minggu: defisit ~500/hari -> {:.0} kkal/hari",
                    (bmr * f - 500.0).round()
                );
            }
        }
        "ideal" => {
            let Some(cm) = num(1) else {
                println!("Contoh: body-metrics ideal 170");
                return;
            };
            let h = cm / 100.0;
            println!(
                "Tinggi {cm} cm: rentang berat ideal {:.1}–{:.1} kg (BMI 18.5–24.9)",
                18.5 * h * h,
                24.9 * h * h
            );
        }
        _ => println!("Perintah tak dikenal: '{cmd}' (pakai bmi/bmr/tdee/ideal, lihat --help)"),
    }
}
