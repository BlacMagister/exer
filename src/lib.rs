use std::collections::HashSet;
type Res<T> = Result<T, String>;

struct Parser<'a> {
    rest: &'a str,
    names: &'a mut HashSet<String>,
}

impl Parser<'_> {
    fn eat(&mut self, s: &str) -> bool {
        self.rest = self.rest.trim_start();
        if let Some(t) = self.rest.strip_prefix(s) {
            self.rest = t;
            true
        } else {
            false
        }
    }
    fn need(&mut self, s: &str) -> Res<()> {
        if self.eat(s) {
            Ok(())
        } else {
            Err(format!("diharapkan '{s}'"))
        }
    }
    fn name(&mut self) -> Res<String> {
        let s = self.rest.trim_start();
        let n = s
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
            .count();
        if n == 0 || s.as_bytes()[0].is_ascii_digit() {
            return Err("nama tidak valid".into());
        }
        self.rest = &s[n..];
        Ok(s[..n].into())
    }
    fn expr(&mut self, min: u8, depth: u8) -> Res<String> {
        if depth > 64 {
            return Err("ekspresi terlalu dalam".into());
        }
        let mut left = if self.eat("(") {
            let e = self.expr(0, depth + 1)?;
            self.need(")")?;
            e
        } else if self.eat("-") {
            format!("(-{})", self.expr(3, depth + 1)?)
        } else if self.rest.starts_with(|c: char| c.is_ascii_digit()) {
            let n = self.rest.bytes().take_while(u8::is_ascii_digit).count();
            let value = self.rest[..n]
                .parse::<i64>()
                .map_err(|_| "angka terlalu besar")?;
            self.rest = &self.rest[n..];
            format!("{value}i64")
        } else {
            let id = self.name()?;
            if self.names.contains(&id) {
                format!("v_{id}")
            } else {
                return Err(format!("variabel '{id}' belum dikenal"));
            }
        };
        loop {
            self.rest = self.rest.trim_start();
            let op = self.rest.chars().next().unwrap_or(' ');
            let p = match op {
                '+' | '-' => 1,
                '*' | '/' | '%' => 2,
                _ => break,
            };
            if p < min {
                break;
            }
            self.rest = &self.rest[1..];
            let right = self.expr(p + 1, depth + 1)?;
            left = format!("({left} {op} {right})");
        }
        Ok(left)
    }
    fn value(&mut self) -> Res<String> {
        let parallel = self.eat("parallel_sum(");
        if !parallel && !self.eat("sum(") {
            return self.expr(0, 0);
        }
        let var = self.name()?;
        if self.name()? != "in" {
            return Err("diharapkan 'in'".into());
        }
        let lo = self.expr(0, 0)?;
        self.need("..")?;
        let hi = self.expr(0, 0)?;
        self.need(",")?;
        if !self.names.insert(var.clone()) {
            return Err("nama indeks sudah dipakai".into());
        }
        let body = self.expr(0, 0)?;
        self.names.remove(&var);
        self.need(")")?;
        Ok(format!("reduce({lo},{hi},{parallel},|v_{var}|{body})"))
    }
    fn statement(&mut self) -> Res<String> {
        let id = self.name()?;
        let code = if id == "print" {
            self.need("(")?;
            let e = if self.eat("\"") {
                let (s, t) = self.rest.split_once('"').ok_or("teks belum ditutup")?;
                self.rest = t;
                format!("{s:?}")
            } else {
                self.value()?
            };
            self.need(")")?;
            format!("println!(\"{{}}\", {e});")
        } else {
            self.need("=")?;
            let e = self.value()?;
            if !self.names.insert(id.clone()) {
                return Err(format!("'{id}' sudah didefinisikan"));
            }
            format!("let v_{id}={e};")
        };
        if !self.rest.trim().is_empty() {
            return Err(format!("token berlebih '{}'", self.rest.trim()));
        }
        Ok(code)
    }
}

pub fn compile(source: &str) -> Res<String> {
    let mut out = String::from("#![allow(unused, non_snake_case)]\n");
    out.push_str(include_str!("runtime.txt"));
    out.push_str("fn main(){\n");
    let mut names = HashSet::new();
    let mut opened = false;
    let mut closed = false;
    for (i, line) in source.lines().enumerate() {
        let s = line.trim();
        if s.is_empty() || s.starts_with("//") {
            continue;
        }
        let num = i + 1;
        if !opened {
            if s != "fn main() {" {
                return Err(format!("baris {num}: diharapkan fn main() {{"));
            }
            opened = true;
            continue;
        }
        if closed {
            return Err(format!("baris {num}: kode setelah main"));
        }
        if s == "}" {
            closed = true;
            continue;
        }
        let code = Parser {
            rest: s,
            names: &mut names,
        }
        .statement()
        .map_err(|e| format!("baris {num}: {e}"))?;
        out.push_str(&code);
        out.push('\n');
    }
    if !closed {
        return Err("main tidak lengkap".into());
    }
    out.push_str("}\n");
    Ok(out)
}
