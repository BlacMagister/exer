use super::*;
pub(super) fn number(t: &str) -> Res<()> {
    if matches!(t, INT | "i128" | "f64") {
        Ok(())
    } else {
        Err("tipe numerik diperlukan".into())
    }
}
pub(super) fn display(t: &str) -> bool {
    number(t).is_ok() || matches!(t, TEXT | BOOL)
}
impl Parser<'_> {
    pub(super) fn type_name(&mut self, d: u8) -> Res<Ty> {
        if d > 32 {
            return Err("tipe terlalu dalam".into());
        }
        let id = self.name()?;
        let key = format!("E_{id}");
        match id.as_str() {
            "i64" | "bool" | "f64" | "i128" => Ok(id),
            "str" => Ok(TEXT.into()),
            "T" if self.ctx.generic && d == 0 => Ok(id),
            "List" | "HashMap" | "HashSet" | "Shared" => self.collection_type(&id, d),
            "Option" | "Result" => {
                self.need("<")?;
                let a = self.type_name(d + 1)?;
                let ty = if id == "Result" {
                    self.need(",")?;
                    let b = self.type_name(d + 1)?;
                    format!("Result<{a},{b}>")
                } else {
                    format!("Option<{a}>")
                };
                self.need(">")?;
                Ok(ty)
            }
            _ if self.ctx.records.contains_key(&key) || self.ctx.enums.contains_key(&key) => {
                Ok(key)
            }
            _ => Err(format!("tipe tidak dikenal: {id}")),
        }
    }
    pub(super) fn declaration(&mut self) -> Res<String> {
        let record = self.name()? == "struct";
        let id = self.name()?;
        let key = format!("E_{id}");
        if matches!(
            id.as_str(),
            "i64"
                | "i128"
                | "f64"
                | "bool"
                | "str"
                | "Option"
                | "Result"
                | "T"
                | "match"
                | "true"
                | "false"
                | "Some"
                | "None"
                | "Ok"
                | "Err"
                | "len"
                | "sum"
                | "parallel_sum"
        ) || self.ctx.records.contains_key(&key)
            || self.ctx.enums.contains_key(&key)
            || builtin(&id)
            || self.ctx.functions.contains_key(&id)
        {
            return Err("nama tipe tidak tersedia".into());
        }
        self.need("{")?;
        let mut names = vec![];
        let mut fields = vec![];
        let mut code = vec![];
        loop {
            let name = self.name()?;
            if names.contains(&name) {
                return Err("anggota ganda".into());
            }
            names.push(name.clone());
            if record {
                self.need(":")?;
                let t = self.ty()?;
                code.push(format!("p_{name}:{t}"));
                fields.push((name, t));
            } else {
                code.push(format!("V_{name}"))
            }
            if self.eat("}") {
                break;
            }
            self.need(",")?;
        }
        if !self.rest.trim().is_empty() {
            return Err("token setelah deklarasi".into());
        }
        let kind = if record {
            self.ctx.records.insert(key.clone(), fields);
            "struct"
        } else {
            self.ctx.enums.insert(key.clone(), names);
            "enum"
        };
        Ok(format!(
            "#[derive(Clone,Debug,PartialEq)] {kind} {key} {{{}}}",
            code.join(",")
        ))
    }
    pub(super) fn variant(&mut self, id: &str) -> Res<Value> {
        let key = format!("E_{id}");
        let name = self.name()?;
        if !self.ctx.enums.get(&key).is_some_and(|v| v.contains(&name)) {
            return Err("varian tidak dikenal".into());
        }
        Ok(Value(key.clone(), format!("{key}::V_{name}")))
    }
    pub(super) fn interpolate(&mut self) -> Res<Value> {
        let (mut s, tail) = self.rest.split_once('"').ok_or("teks belum ditutup")?;
        self.rest = tail;
        let mut fmt = String::new();
        let mut args = vec![];
        while let Some((prefix, rest)) = s.split_once('{') {
            fmt.push_str(&prefix.replace('}', "}}"));
            let (id, next) = rest.split_once('}').ok_or("interpolasi belum ditutup")?;
            let ty = self
                .ctx
                .vars
                .get(id)
                .ok_or("nama interpolasi tidak dikenal")?;
            fmt.push_str(if display(ty) { "{}" } else { "{:?}" });
            args.push(format!("v_{id}"));
            s = next;
        }
        fmt.push_str(&s.replace('}', "}}"));
        Ok(Value(
            TEXT.into(),
            format!("format!({fmt:?},{})", args.join(",")),
        ))
    }
    pub(super) fn wrapper(&mut self, id: &str, d: u8) -> Res<Value> {
        if id == "None" {
            self.need("<")?;
            let t = self.type_name(1)?;
            self.need(">")?;
            return Ok(Value(format!("Option<{t}>"), format!("None::<{t}>")));
        }
        let other = if id == "Some" {
            String::new()
        } else {
            self.need("<")?;
            let t = self.type_name(1)?;
            self.need(">")?;
            t
        };
        self.need("(")?;
        let Value(t, v) = self.expr(0, d)?;
        self.need(")")?;
        let (ty, code) = match id {
            "Some" => (format!("Option<{t}>"), format!("Some({v})")),
            "Ok" => (
                format!("Result<{t},{other}>"),
                format!("Ok::<{t},{other}>({v})"),
            ),
            _ => (
                format!("Result<{other},{t}>"),
                format!("Err::<{other},{t}>({v})"),
            ),
        };
        Ok(Value(ty, code))
    }
    pub(super) fn match_expr(&mut self, d: u8) -> Res<Value> {
        let Value(t, v) = self.expr(0, d)?;
        self.need("{")?;
        let mut patterns = HashMap::new();
        if let Some(inner) = t.strip_prefix("Option<") {
            patterns.insert(
                "Some".to_string(),
                Some(inner[..inner.len() - 1].to_string()),
            );
            patterns.insert("None".into(), None);
        } else if let Some(inner) = t.strip_prefix("Result<") {
            let mut depth = 0;
            let comma = inner
                .find(|c| match c {
                    '<' => {
                        depth += 1;
                        false
                    }
                    '>' => {
                        depth -= 1;
                        false
                    }
                    ',' => depth == 0,
                    _ => false,
                })
                .ok_or("Result tidak valid")?;
            patterns.insert("Ok".into(), Some(inner[..comma].into()));
            patterns.insert("Err".into(), Some(inner[comma + 1..inner.len() - 1].into()));
        } else {
            for name in self
                .ctx
                .enums
                .get(&t)
                .ok_or("match memerlukan enum, Option atau Result")?
            {
                patterns.insert(name.clone(), None);
            }
        }
        let mut arms = vec![];
        let mut result = None;
        loop {
            let name = self.name()?;
            let payload = patterns
                .remove(&name)
                .ok_or("pola ganda atau tidak dikenal")?;
            let mut bound = None;
            let pat = if let Some(ty) = payload {
                self.need("(")?;
                let id = self.name()?;
                self.need(")")?;
                self.bind(&id, &ty)?;
                bound = Some(id.clone());
                format!("{name}(v_{id})")
            } else if self.ctx.enums.contains_key(&t) {
                format!("{t}::V_{name}")
            } else {
                name
            };
            self.need("=>")?;
            let value = self.expr(0, d)?;
            let ty = result.get_or_insert_with(|| value.0.clone());
            let code = value.expect(ty)?;
            arms.push(format!("{pat}=>{code}"));
            if let Some(id) = bound {
                self.ctx.vars.remove(&id);
            }
            if self.eat("}") {
                break;
            }
            self.need(",")?;
        }
        if !patterns.is_empty() {
            return Err("match belum lengkap".into());
        }
        Ok(Value(
            result.unwrap(),
            format!("(match {v} {{{}}})", arms.join(",")),
        ))
    }
}
