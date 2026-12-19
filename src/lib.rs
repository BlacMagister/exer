use std::collections::HashMap;
type Res<T> = Result<T, String>;
mod collections;
use collections::{builtin, inner, read};
mod extensions;
use extensions::{display, number};
mod imports;
pub use imports::compile_file;
type Ty = String;
const INT: &str = "i64";
const BOOL: &str = "bool";
const TEXT: &str = "String";
const ARRAY: &str = "std::sync::Arc<[i64]>";
struct Value(Ty, String);
impl Value {
    fn expect(self, t: &str) -> Res<String> {
        if self.0 == t {
            Ok(self.1)
        } else {
            Err(format!("diharapkan {t}, ditemukan {}", self.0))
        }
    }
}
#[derive(Default)]
struct Context {
    records: HashMap<Ty, Vec<(String, Ty)>>,
    enums: HashMap<Ty, Vec<String>>,
    mutable: std::collections::HashSet<String>,
    generic: bool,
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
            return Ok(ARRAY.into());
        }
        self.type_name(0)
    }
    fn bind(&mut self, id: &str, t: &str) -> Res<()> {
        if matches!(
            id,
            "mut"
                | "match"
                | "Some"
                | "None"
                | "Ok"
                | "Err"
                | "true"
                | "false"
                | "if"
                | "else"
                | "for"
                | "return"
                | "print"
                | "fn"
        ) || self.ctx.vars.insert(id.into(), t.into()).is_some()
        {
            return Err(format!("nama '{id}' tidak tersedia"));
        }
        Ok(())
    }
    fn call(&mut self, id: &str, d: u8) -> Res<Value> {
        if let Some(fields) = self.ctx.records.get(&format!("E_{id}")).cloned() {
            let mut values = vec![];
            for (name, t) in fields {
                if !values.is_empty() {
                    self.need(",")?
                }
                let v = self.expr(0, d)?.expect(&t)?;
                values.push(format!("p_{name}:{v}"));
            }
            self.need(")")?;
            return Ok(Value(
                format!("E_{id}"),
                format!("E_{id}{{{}}}", values.join(",")),
            ));
        }
        if matches!(id, "len" | "get" | "contains" | "share" | "load") {
            return self.access(id, d);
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
                INT.into(),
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
        let mut concrete = None;
        for t in params {
            if !args.is_empty() {
                self.need(",")?
            }
            let arg = self.expr(0, d)?;
            let expected = if t == "T" {
                concrete.get_or_insert_with(|| arg.0.clone()).clone()
            } else {
                t
            };
            args.push(arg.expect(&expected)?);
        }
        self.need(")")?;
        let result = if result == "T" {
            concrete.ok_or("T tidak dapat disimpulkan")?
        } else {
            result
        };
        Ok(Value(result, format!("f_{id}({})", args.join(","))))
    }
    fn atom(&mut self, d: u8) -> Res<Value> {
        if self.eat("(") {
            let v = self.expr(0, d)?;
            self.need(")")?;
            return Ok(v);
        }
        if self.eat("-") {
            let v = self.expr(6, d)?;
            number(&v.0)?;
            return Ok(Value(v.0, format!("(-{})", v.1)));
        }
        if self.eat("!") {
            return Ok(Value(
                BOOL.into(),
                format!("(!{})", self.expr(6, d)?.expect(BOOL)?),
            ));
        }
        if self.eat("f\"") {
            return self.interpolate();
        }
        if self.eat("\"") {
            let (s, t) = self.rest.split_once('"').ok_or("teks belum ditutup")?;
            self.rest = t;
            return Ok(Value(TEXT.into(), format!("String::from({s:?})")));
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
                ARRAY.into(),
                format!("std::sync::Arc::<[i64]>::from(vec![{}])", values.join(",")),
            ));
        }
        let n = self.rest.bytes().take_while(u8::is_ascii_digit).count();
        if n > 0 {
            if self.rest[n..].starts_with('.') && !self.rest[n..].starts_with("..") {
                let end = n
                    + 1
                    + self.rest[n + 1..]
                        .bytes()
                        .take_while(u8::is_ascii_digit)
                        .count();
                if end == n + 1 {
                    return Err("desimal tidak lengkap".into());
                }
                let literal = &self.rest[..end];
                if !literal.parse::<f64>().is_ok_and(f64::is_finite) {
                    return Err("desimal terlalu besar".into());
                }
                self.rest = &self.rest[end..];
                return Ok(Value("f64".into(), format!("{literal}f64")));
            }
            let digits = &self.rest[..n];
            self.rest = &self.rest[n..];
            if self.rest.starts_with("i128") {
                self.rest = &self.rest[4..];
                let value = digits.parse::<i128>().map_err(|_| "angka terlalu besar")?;
                return Ok(Value("i128".into(), format!("{value}i128")));
            }
            let value = digits.parse::<i64>().map_err(|_| "angka terlalu besar")?;
            return Ok(Value(INT.into(), format!("{value}i64")));
        }
        let id = self.name()?;
        if matches!(id.as_str(), "List" | "HashMap" | "HashSet")
            && self.rest.trim_start().starts_with('<')
            && !self.ctx.vars.contains_key(&id)
        {
            return self.empty(&id);
        }
        if id == "match" {
            return self.match_expr(d);
        }
        if self.eat("::") {
            return self.variant(&id);
        }
        if matches!(id.as_str(), "Some" | "None" | "Ok" | "Err") {
            return self.wrapper(&id, d);
        }
        if id == "true" || id == "false" {
            return Ok(Value(BOOL.into(), id));
        }
        if self.eat("(") {
            return self.call(&id, d);
        }
        let t = self
            .ctx
            .vars
            .get(&id)
            .cloned()
            .ok_or_else(|| format!("variabel '{id}' belum dikenal"))?;
        let code = if !matches!(t.as_str(), INT | BOOL | "f64" | "i128") {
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
        while !self.rest.trim_start().starts_with("..") && self.eat(".") {
            let key = self.name()?;
            let ty = self
                .ctx
                .records
                .get(&left.0)
                .and_then(|fs| fs.iter().find(|(k, _)| k == &key))
                .ok_or("field tidak dikenal")?
                .1
                .clone();
            let base = read(&left.1);
            let suffix = if base != left.1 && !matches!(ty.as_str(), INT | BOOL | "f64" | "i128") {
                ".clone()"
            } else {
                ""
            };
            left = Value(ty, format!("({base}).p_{key}{suffix}"));
        }
        if self.eat("[") {
            let array = left.expect(ARRAY)?;
            let a = read(&array);
            let i = self.expr(0, d + 1)?.expect(INT)?;
            self.need("]")?;
            left = Value(INT.into(), format!("at(&{a},{i})"));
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
                "==" | "!=" => (3, left.0.as_str(), BOOL),
                "<" | ">" | "<=" | ">=" => (3, left.0.as_str(), BOOL),
                "+" | "-" => (4, left.0.as_str(), left.0.as_str()),
                _ => (5, left.0.as_str(), left.0.as_str()),
            };
            if prec < min {
                return Ok(left);
            }
            self.rest = &self.rest[op.len()..];
            if !matches!(op, "==" | "!=" | "&&" | "||") {
                number(input)?
            }
            if left.0 != input {
                return Err(format!("diharapkan {input}, ditemukan {}", left.0));
            }
            let a = &left.1;
            let b = self.expr(prec + 1, d + 1)?.expect(input)?;
            left = Value(output.into(), format!("({a} {op} {b})"));
        }
        Err("ekspresi terlalu panjang".into())
    }
    fn header(&mut self) -> Res<(String, Ty)> {
        if self.name()? != "fn" {
            return Err("diharapkan fn".into());
        }
        let id = self.name()?;
        self.ctx.generic = id != "main" && self.eat("<T>");
        self.need("(")?;
        if id == "main" {
            self.need(")")?;
            self.need("{")?;
            return Ok(("fn main(){".into(), "()".into()));
        }
        if matches!(
            id.as_str(),
            "len" | "sum" | "parallel_sum" | "true" | "false" | "print"
        ) || self.ctx.records.contains_key(&format!("E_{id}"))
            || matches!(id.as_str(), "Some" | "None" | "Ok" | "Err" | "match")
            || builtin(&id)
            || self.ctx.functions.contains_key(&id)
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
                self.bind(&arg, &t)?;
                types.push(t.clone());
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
        let generic = if self.ctx.generic {
            if !types.iter().any(|t| t == "T") {
                return Err("parameter T diperlukan".into());
            }
            "<T:Clone+PartialEq+std::fmt::Debug>"
        } else {
            ""
        };
        self.ctx
            .functions
            .insert(id.clone(), (types, result.clone()));
        Ok((
            format!("fn f_{id}{generic}({})->{result}{{", args.join(",")),
            result,
        ))
    }
    fn statement(&mut self, frames: &mut Vec<Frame>, result: &str) -> Res<String> {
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
                    let mut element = INT.to_string();
                    let iter = if self.eat("..") {
                        let lo = start.expect(INT)?;
                        let hi = self.expr(0, 0)?.expect(INT)?;
                        format!("{lo}..{hi}")
                    } else {
                        if let Some(t) = inner(&start.0, "List") {
                            element = t.to_owned();
                            format!("({}).iter().cloned()", start.1)
                        } else {
                            format!("({}).iter().copied()", start.expect(ARRAY)?)
                        }
                    };
                    self.bind(&var, &element)?;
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
            "push" | "add" | "put" if self.rest.trim_start().starts_with('(') => self.update(&id),
            "return" => {
                let owned = self.expr(0, 0)?.expect(result)?;
                let value = read(&owned);
                frames.last_mut().unwrap().returns = true;
                Ok(format!("return {value};"))
            }
            "print" => {
                self.need("(")?;
                let Value(t, v) = self.expr(0, 0)?;
                self.need(")")?;
                let v = read(&v);
                let fmt = if display(&t) { "{}" } else { "{:?}" };
                Ok(format!("println!(\"{fmt}\",{v});"))
            }
            _ => {
                let mutable = id == "mut";
                let id = if mutable { self.name()? } else { id };
                let annotation = if self.eat(":") {
                    Some(self.ty()?)
                } else {
                    None
                };
                self.need("=")?;
                let v = self.expr(0, 0)?;
                if !mutable && annotation.is_none() && self.ctx.mutable.contains(&id) {
                    let code = v.expect(&self.ctx.vars[&id])?;
                    return Ok(format!("v_{id}={code};"));
                }
                let t = annotation.unwrap_or_else(|| v.0.clone());
                let code = v.expect(&t)?;
                self.bind(&id, &t)?;
                let prefix = if mutable {
                    self.ctx.mutable.insert(id.clone());
                    "mut "
                } else {
                    ""
                };
                Ok(format!("let {prefix}v_{id}:{t}={code};"))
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
            if s.starts_with("struct ") || s.starts_with("enum ") {
                return p.declaration();
            }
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
            p.ctx.mutable.retain(|k| p.ctx.vars.contains_key(k));
            if self.frames.is_empty() {
                p.ctx.generic = false
            }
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
            p.statement(&mut self.frames, &self.result)?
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
        "#![allow(unused, non_camel_case_types, non_snake_case, unconditional_panic, arithmetic_overflow)]\n",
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
