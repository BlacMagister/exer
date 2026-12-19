use super::*;

// All type names here are canonical Rust types emitted by the parser.
pub(super) fn inner<'a>(ty: &'a str, kind: &str) -> Option<&'a str> {
    ty.strip_prefix(kind)?.strip_prefix('<')?.strip_suffix('>')
}
pub(super) fn read(code: &str) -> &str {
    // Only elide a clone on a plain variable. A temporary can own its fields.
    if let Some(id) = code.strip_suffix(".clone()") {
        if id.starts_with("v_") && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return id;
        }
    }
    code
}
pub(super) fn builtin(id: &str) -> bool {
    matches!(
        id,
        "List"
            | "HashMap"
            | "HashSet"
            | "Shared"
            | "share"
            | "load"
            | "get"
            | "contains"
            | "push"
            | "put"
            | "add"
    )
}
impl Parser<'_> {
    pub(super) fn collection_type(&mut self, id: &str, d: u8) -> Res<Ty> {
        self.need("<")?;
        let key = self.type_name(d + 1)?;
        if matches!(id, "HashMap" | "HashSet")
            && !matches!(key.as_str(), TEXT | BOOL | INT | "i128")
        {
            return Err("kunci harus str, bool, i64 atau i128".into());
        }
        let args = if id == "HashMap" {
            self.need(",")?;
            format!("{key},{}", self.type_name(d + 1)?)
        } else {
            key
        };
        self.need(">")?;
        Ok(format!("{id}<{args}>"))
    }
    pub(super) fn empty(&mut self, id: &str) -> Res<Value> {
        let ty = self.collection_type(id, 0)?;
        self.need("(")?;
        self.need(")")?;
        Ok(Value(ty.clone(), format!("<{ty}>::default()")))
    }
    pub(super) fn access(&mut self, id: &str, d: u8) -> Res<Value> {
        let Value(t, code) = self.expr(0, d)?;
        let a = read(&code);
        let value = match id {
            "share" => Value(format!("Shared<{t}>"), format!("Shared::new({code})")),
            "load" => Value(
                inner(&t, "Shared").ok_or("load memerlukan Shared")?.into(),
                format!("({a}).as_ref().clone()"),
            ),
            "len"
                if t == ARRAY
                    || ["List", "HashSet", "HashMap"]
                        .iter()
                        .any(|k| inner(&t, k).is_some()) =>
            {
                Value(INT.into(), format!("(({a}).len() as i64)"))
            }
            "contains" => {
                let key = inner(&t, "HashSet").ok_or("contains memerlukan HashSet")?;
                self.need(",")?;
                let k = self.expr(0, d)?.expect(key)?;
                let k = read(&k);
                Value(BOOL.into(), format!("({a}).contains(&{k})"))
            }
            "get" => {
                self.need(",")?;
                let index = self.expr(0, d)?;
                if let Some(element) = inner(&t, "List") {
                    let i = index.expect(INT)?;
                    Value(
                        format!("Option<{element}>"),
                        format!("({a}).get(usize::try_from({i}).unwrap_or(usize::MAX)).cloned()"),
                    )
                } else {
                    let (key, val) = inner(&t, "HashMap")
                        .and_then(|s| s.split_once(','))
                        .ok_or("get memerlukan List atau HashMap")?;
                    let k = index.expect(key)?;
                    let k = read(&k);
                    Value(
                        format!("Option<{val}>"),
                        format!("({a}).get(&{k}).cloned()"),
                    )
                }
            }
            _ => return Err(format!("tipe {t} tidak cocok untuk {id}")),
        };
        self.need(")")?;
        Ok(value)
    }
    pub(super) fn update(&mut self, id: &str) -> Res<String> {
        self.need("(")?;
        let var = self.name()?;
        if !self.ctx.mutable.contains(&var) {
            return Err("koleksi harus mut".into());
        }
        let t = self.ctx.vars[&var].clone();
        let (kind, method) = match id {
            "put" => ("HashMap", "insert"),
            "add" => ("HashSet", "insert"),
            _ => ("List", "push"),
        };
        let types = inner(&t, kind).ok_or_else(|| format!("{id} memerlukan {kind}"))?;
        let mut args = vec![];
        let mut bindings = String::new();
        // Evaluate all arguments before taking an exclusive borrow of the target.
        let parts: Vec<_> = if id == "put" {
            types.splitn(2, ',').collect()
        } else {
            vec![types]
        };
        for ty in parts {
            self.need(",")?;
            let expr = self.expr(0, 0)?.expect(ty)?;
            let arg = format!("arg{}", args.len());
            bindings.push_str(&format!("let {arg}={expr};"));
            args.push(arg);
        }
        self.need(")")?;
        Ok(format!(
            "{{{bindings}Shared::make_mut(&mut v_{var}).{method}({});}}",
            args.join(",")
        ))
    }
}
