//! Calculator GUI — kalkulator infix modern dengan keypad & riwayat.
//! Contoh: calculator-gui [--smoke]

use tools_shared::args;

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Num(f64),
    Op(char),
    LParen,
    RParen,
}

fn precedence(op: char) -> i32 {
    match op {
        '^' => 4,
        '*' | '/' | '%' => 3,
        '+' | '-' => 2,
        _ => 0,
    }
}

fn tokenize(expr: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = expr.chars().collect();
    let mut tokens = Vec::new();
    let mut i = 0usize;
    let mut expect_operand = true;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c.is_ascii_digit() || c == '.' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            let text: String = chars[start..i].iter().collect();
            let n: f64 = text.parse().map_err(|_| format!("angka tidak valid: {text}"))?;
            tokens.push(Token::Num(n));
            expect_operand = false;
            continue;
        }
        match c {
            '(' => {
                tokens.push(Token::LParen);
                i += 1;
                expect_operand = true;
            }
            ')' => {
                tokens.push(Token::RParen);
                i += 1;
                expect_operand = false;
            }
            '+' | '-' | '*' | '/' | '%' | '^' => {
                if c == '-' && expect_operand {
                    tokens.push(Token::Num(0.0));
                    tokens.push(Token::Op('-'));
                    i += 1;
                    expect_operand = true;
                } else {
                    tokens.push(Token::Op(c));
                    i += 1;
                    expect_operand = true;
                }
            }
            _ => return Err(format!("karakter tak dikenal: '{c}'")),
        }
    }
    Ok(tokens)
}

fn eval(expr: &str) -> Result<f64, String> {
    let tokens = tokenize(expr)?;
    // shunting-yard
    let mut out: Vec<Token> = Vec::new();
    let mut ops: Vec<Token> = Vec::new();
    for t in &tokens {
        match t {
            Token::Num(_) => out.push(t.clone()),
            Token::Op(op) => {
                while let Some(Token::Op(top)) = ops.last() {
                    let (tp, cp) = (precedence(*top), precedence(*op));
                    if tp > cp || (tp == cp && *op != '^') {
                        out.push(ops.pop().unwrap());
                    } else {
                        break;
                    }
                }
                ops.push(t.clone());
            }
            Token::LParen => ops.push(t.clone()),
            Token::RParen => {
                let mut found = false;
                while let Some(top) = ops.pop() {
                    if top == Token::LParen {
                        found = true;
                        break;
                    }
                    out.push(top);
                }
                if !found {
                    return Err("kurung tutup berlebih".into());
                }
            }
        }
    }
    while let Some(top) = ops.pop() {
        if top == Token::LParen {
            return Err("kurung buka belum ditutup".into());
        }
        out.push(top);
    }
    // RPN eval
    let mut stack: Vec<f64> = Vec::new();
    for t in out {
        match t {
            Token::Num(n) => stack.push(n),
            Token::Op(op) => {
                let b = stack.pop().ok_or("ekspresi tidak lengkap")?;
                let x = stack.pop().ok_or("ekspresi tidak lengkap")?;
                let r = match op {
                    '+' => x + b,
                    '-' => x - b,
                    '*' => x * b,
                    '/' => {
                        if b == 0.0 {
                            return Err("pembagian dengan nol".into());
                        }
                        x / b
                    }
                    '%' => {
                        if b == 0.0 {
                            return Err("modulo dengan nol".into());
                        }
                        x % b
                    }
                    '^' => x.powf(b),
                    _ => return Err(format!("operator tak dikenal: {op}")),
                };
                stack.push(r);
            }
            _ => return Err("token kurung tersisa".into()),
        }
    }
    if stack.len() == 1 {
        Ok(stack[0])
    } else {
        Err("ekspresi tidak lengkap".into())
    }
}

fn fmt_num(n: f64) -> String {
    if n == n.trunc() && n.abs() < 9.0e15 {
        format!("{}", n as i64)
    } else {
        let s = format!("{n:.10}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

struct CalcApp {
    expr: String,
    display: String,
    history: Vec<String>,
}

impl CalcApp {
    fn press(&mut self, key: &str) {
        match key {
            "C" => {
                self.expr.clear();
                self.display.clear();
            }
            "⌫" => {
                self.expr.pop();
            }
            "=" => {
                let machine = self.expr.replace('×', "*").replace('÷', "/");
                match eval(&machine) {
                    Ok(v) => {
                        let result = fmt_num(v);
                        self.history.push(format!("{} = {}", self.expr, result));
                        self.display = result.clone();
                        self.expr = result;
                    }
                    Err(e) => self.display = format!("Error: {e}"),
                }
            }
            "+/-" => {
                if let Some(rest) = self.expr.strip_prefix('-') {
                    self.expr = rest.to_string();
                } else {
                    self.expr = format!("-{}", self.expr);
                }
            }
            _ => self.expr.push_str(key),
        }
    }
}

impl eframe::App for CalcApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Ekspresi:");
                ui.add(
                    egui::TextEdit::singleline(&mut self.expr)
                        .desired_width(300.0)
                        .hint_text("2*(3+4)^2"),
                );
            });
            if !self.display.is_empty() {
                ui.heading(&self.display);
            }
            let rows: Vec<[&str; 4]> = vec![
                ["C", "(", ")", "÷"],
                ["7", "8", "9", "×"],
                ["4", "5", "6", "-"],
                ["1", "2", "3", "+"],
                ["0", ".", "=", "%"],
            ];
            for row in rows {
                ui.horizontal(|ui| {
                    for key in row {
                        let resp = ui.add(
                            egui::Button::new(key).min_size(egui::vec2(64.0, 40.0)),
                        );
                        if resp.clicked() {
                            self.press(key);
                        }
                    }
                });
            }
            ui.horizontal(|ui| {
                if ui.button("+/-").clicked() {
                    self.press("+/-");
                }
                if ui.button("⌫ hapus").clicked() {
                    self.press("⌫");
                }
            });
            ui.separator();
            ui.heading("Riwayat");
            egui::ScrollArea::vertical().show(ui, |ui| {
                for h in self.history.iter().rev().take(20) {
                    ui.label(egui::RichText::new(h).monospace());
                }
                if self.history.is_empty() {
                    ui.label("Belum ada perhitungan.");
                }
            });
        });
    }
}

fn main() {
    let a = args();
    if a.iter().any(|x| x == "--help" || x == "-h") {
        println!("calculator-gui — kalkulator GUI (keypad + riwayat). --smoke untuk tes evaluator.");
        return;
    }
    if a.iter().any(|x| x == "--smoke") {
        match eval("2*(3+4)^2") {
            Ok(v) => println!("smoke: 2*(3+4)^2 = {}", fmt_num(v)),
            Err(e) => println!("smoke gagal: {e}"),
        }
        return;
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([420.0, 560.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Calculator",
        options,
        Box::new(move |_cc| {
            Ok(Box::new(CalcApp {
                expr: String::new(),
                display: String::new(),
                history: Vec::new(),
            }))
        }),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eval_basics() {
        assert_eq!(eval("2*(3+4)^2").unwrap(), 98.0);
        assert_eq!(eval("-5+3").unwrap(), -2.0);
        assert!(eval("1/0").is_err());
    }
}
