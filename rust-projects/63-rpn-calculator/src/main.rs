//! RPN Calculator — evaluasi ekspresi Reverse Polish Notation dan infix.
//! Contoh: rpn-calculator 3 4 + 2 *
//!         rpn-calculator --infix "2 * (3 + 4) ^ 2"
//! Operator: + - * / % ^ (pangkat). Kurung hanya untuk mode infix.

use tools_shared::{args, has_flag};

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Num(f64),
    Op(char),
    LParen,
    RParen,
}

fn fmt_num(n: f64) -> String {
    if n == n.trunc() && n.abs() < 9.0e15 {
        format!("{}", n as i64)
    } else {
        let s = format!("{n:.10}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn apply_op(stack: &mut Vec<f64>, op: char) -> Result<(), String> {
    let b = stack.pop().ok_or("stack kosong untuk operator")?;
    let a = stack.pop().ok_or("stack kosong untuk operator")?;
    let r = match op {
        '+' => a + b,
        '-' => a - b,
        '*' => a * b,
        '/' => {
            if b == 0.0 {
                return Err("pembagian dengan nol".into());
            }
            a / b
        }
        '%' => {
            if b == 0.0 {
                return Err("modulo dengan nol".into());
            }
            a % b
        }
        '^' => a.powf(b),
        _ => return Err(format!("operator tak dikenal: {op}")),
    };
    stack.push(r);
    Ok(())
}

fn eval_rpn(tokens: &[Token]) -> Result<f64, String> {
    let mut stack: Vec<f64> = Vec::new();
    for t in tokens {
        match t {
            Token::Num(n) => stack.push(*n),
            Token::Op(op) => apply_op(&mut stack, *op)?,
            _ => return Err("kurung tidak valid di mode RPN".into()),
        }
    }
    if stack.len() == 1 {
        Ok(stack[0])
    } else {
        Err(format!("ekspresi tidak lengkap: {} nilai tersisa di stack", stack.len()))
    }
}

fn precedence(op: char) -> i32 {
    match op {
        '^' => 4,
        '*' | '/' | '%' => 3,
        '+' | '-' => 2,
        _ => 0,
    }
}

fn tokenize_infix(expr: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = expr.chars().collect();
    let mut tokens: Vec<Token> = Vec::new();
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
                    // unary minus: 0 - <angka berikutnya>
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

fn infix_to_rpn(tokens: &[Token]) -> Result<Vec<Token>, String> {
    let mut out: Vec<Token> = Vec::new();
    let mut ops: Vec<Token> = Vec::new();
    for t in tokens {
        match t {
            Token::Num(_) => out.push(t.clone()),
            Token::Op(op) => {
                while let Some(Token::Op(top)) = ops.last() {
                    let (tp, cp) = (precedence(*top), precedence(*op));
                    let right_assoc = *op == '^';
                    if tp > cp || (tp == cp && !right_assoc) {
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
                    return Err("kurung tutup tanpa pasangan".into());
                }
            }
        }
    }
    while let Some(top) = ops.pop() {
        if top == Token::LParen {
            return Err("kurung buka tanpa pasangan".into());
        }
        out.push(top);
    }
    Ok(out)
}

fn parse_rpn_text(expr: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    for part in expr.split(|c: char| c.is_whitespace() || c == ',') {
        if part.is_empty() {
            continue;
        }
        if let Ok(n) = part.parse::<f64>() {
            tokens.push(Token::Num(n));
        } else if part.len() == 1 && "+-*/%^".contains(part) {
            tokens.push(Token::Op(part.chars().next().unwrap()));
        } else {
            return Err(format!("token tidak dikenal: '{part}'"));
        }
    }
    Ok(tokens)
}

fn main() {
    let a = args();
    if has_flag(&a, "--help") || has_flag(&a, "-h") {
        println!("rpn-calculator — kalkulator RPN & infix");
        println!("  rpn-calculator 3 4 + 2 *           (RPN, spasi antar token)");
        println!("  rpn-calculator --infix \"2*(3+4)^2\"");
        println!("Operator: + - * / % ^   (kurung hanya mode infix)");
        return;
    }
    let infix = has_flag(&a, "--infix");
    let expr: String = a
        .iter()
        .filter(|w| !w.starts_with('-'))
        .cloned()
        .collect::<Vec<_>>()
        .join(" ");
    if expr.trim().is_empty() {
        println!("Contoh: rpn-calculator 3 4 + 2 *");
        return;
    }
    let result = if infix {
        tokenize_infix(&expr)
            .and_then(|t| infix_to_rpn(&t))
            .and_then(|rpn| eval_rpn(&rpn))
    } else {
        parse_rpn_text(&expr).and_then(|t| eval_rpn(&t))
    };
    match result {
        Ok(v) => println!("{}", fmt_num(v)),
        Err(e) => println!("Error: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rpn_and_infix() {
        let rpn = parse_rpn_text("3 4 + 2 *").unwrap();
        assert_eq!(eval_rpn(&rpn).unwrap(), 14.0);
        let toks = tokenize_infix("2*(3+4)").unwrap();
        let rpn = infix_to_rpn(&toks).unwrap();
        assert_eq!(eval_rpn(&rpn).unwrap(), 14.0);
        let toks = tokenize_infix("-5 + 3").unwrap();
        let rpn = infix_to_rpn(&toks).unwrap();
        assert_eq!(eval_rpn(&rpn).unwrap(), -2.0);
    }
}
