use super::Res;
use std::{collections::HashSet, fs, path::Path};
pub fn compile_file(path: &Path) -> Res<String> {
    let mut source = String::new();
    expand(path, &mut HashSet::new(), &mut HashSet::new(), &mut source)?;
    super::compile(&source)
}
fn expand(
    path: &Path,
    seen: &mut HashSet<std::path::PathBuf>,
    active: &mut HashSet<std::path::PathBuf>,
    out: &mut String,
) -> Res<()> {
    let err = |e| format!("{}: {e}", path.display());
    let file = path.canonicalize().map_err(err)?;
    if seen.contains(&file) {
        return Ok(());
    }
    if active.len() >= 64 || !active.insert(file.clone()) {
        return Err(format!(
            "impor siklik atau terlalu dalam: {}",
            file.display()
        ));
    }
    let text = fs::read_to_string(&file).map_err(err)?;
    let mut header = true;
    for line in text.lines() {
        let s = line.trim();
        if let Some(id) = s.strip_prefix("import ") {
            if !header
                || id.is_empty()
                || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
            {
                return Err(format!("impor tidak valid: {s}"));
            }
            expand(
                &file.with_file_name(format!("{id}.exer")),
                seen,
                active,
                out,
            )?;
        } else {
            if !s.is_empty() && !s.starts_with("//") {
                header = false
            }
            out.push_str(line);
            out.push('\n');
        }
    }
    active.remove(&file);
    seen.insert(file);
    Ok(())
}
