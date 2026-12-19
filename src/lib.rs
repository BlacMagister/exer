use std::collections::HashMap;
type Res<T> = Result<T, String>;
type Ty = &'static str;
const INT: Ty = "i64";
const BOOL: Ty = "bool";
const TEXT: Ty = "&'static str";
const ARRAY: Ty = "std::sync::Arc<[i64]>";
struct Value(Ty, String);
impl Value {
    fn expect(self, t: Ty) -> Res<String> {
        if self.0 == t {
            Ok(self.1)
        } else {
            Err(format!("diharapkan {t}, ditemukan {}", self.0))
        }
    }
}
#[derive(Default)]
struct Context {
    vars: HashMap<String, Ty>,
    functions: HashMap<String, (Vec<Ty>, Ty)>,
}
struct Parser<'a> {
    rest: &'a str,
    ctx: &'a mut Context,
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
    fn ty(&mut self) -> Res<Ty> {
        if self.eat("[") {
            self.need("i64")?;
            self.need("]")?;
            return Ok(ARRAY);
        }
        match self.name()?.as_str() {
            "i64" => Ok(INT),
            "bool" => Ok(BOOL),
            "str" => Ok(TEXT),
            _ => Err("tipe tidak dikenal".into()),
        }
    }
    fn bind(&mut self, id: &str, t: Ty) -> Res<()> {
        if matches!(
            id,
            "true" | "false" | "if" | "else" | "for" | "return" | "print" | "fn"
        ) || self.ctx.vars.insert(id.into(), t).is_some()
        {
            return Err(format!("nama '{id}' tidak tersedia"));
        }
        Ok(())
    }
    fn call(&mut self, id: &str, d: u8) -> Res<Value> {
        if id == "len" {
            let a = self.expr(0, d)?.expect(ARRAY)?;
            self.need(")")?;
            return Ok(Value(INT, format!("(({a}).len() as i64)")));
        }
        if matches!(id, "sum" | "parallel_sum") {
            let index = self.name()?;
            if self.name()? != "in" {
                return Err("diharapkan in".into());
            }
            let lo = self.expr(0, d)?.expect(INT)?;
            self.need("..")?;
            let hi = self.expr(0, d)?.expect(INT)?;
            self.need(",")?;
            self.bind(&index, INT)?;
            let body = self.expr(0, d)?.expect(INT)?;
            self.ctx.vars.remove(&index);
            self.need(")")?;
            return Ok(Value(
                INT,
                format!(
                    "reduce({lo},{hi},{},|v_{index}|{body})",
                    id == "parallel_sum"
                ),
            ));
        }
        let (params, result) = self
            .ctx
            .functions
            .get(id)
            .cloned()
            .ok_or_else(|| format!("fungsi '{id}' belum dikenal"))?;
        let mut args = vec![];
        for t in params {
            if !args.is_empty() {
                self.need(",")?
            }
            args.push(self.expr(0, d)?.expect(t)?);
        }
        self.need(")")?;
        Ok(Value(result, format!("f_{id}({})", args.join(","))))
    }
    fn atom(&mut self, d: u8) -> Res<Value> {
        if self.eat("(") {
            let v = self.expr(0, d)?;
            self.need(")")?;
            return Ok(v);
        }
        if self.eat("-") {
            return Ok(Value(INT, format!("(-{})", self.expr(6, d)?.expect(INT)?)));
        }
        if self.eat("!") {
            return Ok(Value(
                BOOL,
                format!("(!{})", self.expr(6, d)?.expect(BOOL)?),
            ));
        }
        if self.eat("\"") {
            let (s, t) = self.rest.split_once('"').ok_or("teks belum ditutup")?;
            self.rest = t;
            return Ok(Value(TEXT, format!("{s:?}")));
        }
        if self.eat("[") {
            let mut values = vec![];
            if !self.eat("]") {
                loop {
                    values.push(self.expr(0, d)?.expect(INT)?);
                    if self.eat("]") {
                        break;
                    }
                    self.need(",")?;
                }
            }
            return Ok(Value(
                ARRAY,
                format!("std::sync::Arc::<[i64]>::from(vec![{}])", values.join(",")),
            ));
        }
        let n = self.rest.bytes().take_while(u8::is_ascii_digit).count();
        if n > 0 {
            let value = self.rest[..n]
                .parse::<i64>()
                .map_err(|_| "angka terlalu besar")?;
            self.rest = &self.rest[n..];
            return Ok(Value(INT, format!("{value}i64")));
        }
        let id = self.name()?;
        if id == "true" || id == "false" {
            return Ok(Value(BOOL, id));
        }
        if self.eat("(") {
            return self.call(&id, d);
        }
        let t = *self
            .ctx
            .vars
            .get(&id)
            .ok_or_else(|| format!("variabel '{id}' belum dikenal"))?;
        let code = if t == ARRAY {
            format!("v_{id}.clone()")
        } else {
            format!("v_{id}")
        };
        Ok(Value(t, code))
    }
    fn expr(&mut self, min: u8, d: u8) -> Res<Value> {
        if d > 64 {
            return Err("ekspresi terlalu dalam".into());
        }
        let mut left = self.atom(d + 1)?;
        if self.eat("[") {
            let a = left.expect(ARRAY)?;
            let i = self.expr(0, d + 1)?.expect(INT)?;
            self.need("]")?;
            left = Value(INT, format!("at(&{a},{i})"));
        }
        for _ in 0..128 {
            self.rest = self.rest.trim_start();
            let Some(op) = [
                "||", "&&", "==", "!=", "<=", ">=", "<", ">", "+", "-", "*", "/", "%",
            ]
            .into_iter()
            .find(|op| self.rest.starts_with(op)) else {
                return Ok(left);
            };
            let (prec, input, output) = match op {
                "||" => (1, BOOL, BOOL),
                "&&" => (2, BOOL, BOOL),
                "==" | "!=" => (3, left.0, BOOL),
                "<" | ">" | "<=" | ">=" => (3, INT, BOOL),
                "+" | "-" => (4, INT, INT),
                _ => (5, INT, INT),
            };
            if prec < min {
                return Ok(left);
            }
            self.rest = &self.rest[op.len()..];
            let a = left.expect(input)?;
            let b = self.expr(prec + 1, d + 1)?.expect(input)?;
            left = Value(output, format!("({a} {op} {b})"));
        }
        Err("ekspresi terlalu panjang".into())
    }
    fn header(&mut self) -> Res<(String, Ty)> {
        if self.name()? != "fn" {
            return Err("diharapkan fn".into());
        }
        let id = self.name()?;
        self.need("(")?;
        if id == "main" {
            self.need(")")?;
            self.need("{")?;
            return Ok(("fn main(){".into(), "()"));
        }
        if matches!(
            id.as_str(),
            "len" | "sum" | "parallel_sum" | "true" | "false" | "print"
        ) || self.ctx.functions.contains_key(&id)
        {
            return Err("nama fungsi tidak tersedia".into());
        }
        let mut args = vec![];
        let mut types = vec![];
        if !self.eat(")") {
            loop {
                let arg = self.name()?;
                self.need(":")?;
                let t = self.ty()?;
                self.bind(&arg, t)?;
                types.push(t);
                args.push(format!("v_{arg}:{t}"));
                if self.eat(")") {
                    break;
                }
                self.need(",")?;
            }
        }
        self.need("->")?;
        let result = self.ty()?;
        self.need("{")?;
        self.ctx.functions.insert(id.clone(), (types, result));
        Ok((format!("fn f_{id}({})->{result}{{", args.join(",")), result))
    }
    fn statement(&mut self, frames: &mut Vec<Frame>, result: Ty) -> Res<String> {
        let id = self.name()?;
        match id.as_str() {
            "if" | "for" => {
                let saved = self.ctx.vars.clone();
                let code = if id == "if" {
                    let cond = self.expr(0, 0)?.expect(BOOL)?;
                    format!("if {cond} {{")
                } else {
                    let var = self.name()?;
                    if self.name()? != "in" {
                        return Err("diharapkan in".into());
                    }
                    let start = self.expr(0, 0)?;
                    let iter = if self.eat("..") {
                        let lo = start.expect(INT)?;
                        let hi = self.expr(0, 0)?.expect(INT)?;
                        format!("{lo}..{hi}")
                    } else {
                        format!("({}).iter().copied()", start.expect(ARRAY)?)
                    };
                    self.bind(&var, INT)?;
                    format!("for v_{var} in {iter} {{")
                };
                self.need("{")?;
                frames.push(Frame {
                    saved,
                    allow_else: id == "if",
                    ..Default::default()
                });
                Ok(code)
            }
            "return" => {
                let value = self.expr(0, 0)?.expect(result)?;
                frames.last_mut().unwrap().returns = true;
                Ok(format!("return {value};"))
            }
            "print" => {
                self.need("(")?;
                let Value(t, v) = self.expr(0, 0)?;
                self.need(")")?;
                let fmt = if t == ARRAY { "{:?}" } else { "{}" };
                Ok(format!("println!(\"{fmt}\",{v});"))
            }
            _ => {
                let annotation = if self.eat(":") {
                    Some(self.ty()?)
                } else {
                    None
                };
                self.need("=")?;
                let v = self.expr(0, 0)?;
                let t = annotation.unwrap_or(v.0);
                let code = v.expect(t)?;
                self.bind(&id, t)?;
                Ok(format!("let v_{id}:{t}={code};"))
            }
        }
    }
}
#[derive(Default)]
struct Frame {
    saved: HashMap<String, Ty>,
    allow_else: bool,
    returns: bool,
    then_returns: bool,
}
#[derive(Default)]
struct Compiler {
    ctx: Context,
    frames: Vec<Frame>,
    main_seen: bool,
    result: Ty,
}
impl Compiler {
    fn line(&mut self, s: &str) -> Res<String> {
        let mut p = Parser {
            rest: s,
            ctx: &mut self.ctx,
        };
        let code = if self.frames.is_empty() {
            let (header, result) = p.header()?;
            if result == "()" && std::mem::replace(&mut self.main_seen, true) {
                return Err("main ganda".into());
            }
            self.result = result;
            self.frames.push(Frame::default());
            header
        } else if p.eat("}") {
            let frame = self.frames.pop().unwrap();
            p.ctx.vars = frame.saved;
            if p.eat("else") {
                if !frame.allow_else {
                    return Err("else tanpa if".into());
                }
                p.need("{")?;
                self.frames.push(Frame {
                    saved: p.ctx.vars.clone(),
                    then_returns: frame.returns,
                    ..Default::default()
                });
                "}else{".into()
            } else {
                if let Some(parent) = self.frames.last_mut() {
                    parent.returns = frame.then_returns && frame.returns
                } else if self.result != "()" && !frame.returns {
                    return Err("fungsi harus mengembalikan nilai di semua jalur".into());
                }
                "}".into()
            }
        } else {
            if self.frames.last().unwrap().returns {
                return Err("kode setelah return".into());
            }
            p.statement(&mut self.frames, self.result)?
        };
        if !p.rest.trim().is_empty() {
            return Err(format!("token berlebih '{}'", p.rest.trim()));
        }
        Ok(code)
    }
}
pub fn compile(source: &str) -> Res<String> {
    let mut compiler = Compiler::default();
    let mut out = String::from(
        "#![allow(unused, non_snake_case, unconditional_panic, arithmetic_overflow)]\n",
    );
    out.push_str(include_str!("runtime.txt"));
    for (i, line) in source.lines().enumerate() {
        let s = line.trim();
        if s.is_empty() || s.starts_with("//") {
            continue;
        }
        let code = compiler
            .line(s)
            .map_err(|e| format!("baris {}: {e}", i + 1))?;
        out.push_str(&code);
        out.push('\n');
    }
    if !compiler.frames.is_empty() {
        return Err("blok belum ditutup".into());
    }
    if !compiler.main_seen {
        return Err("main belum ada".into());
    }
    Ok(out)
}
