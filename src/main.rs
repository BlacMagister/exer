use std::{env, error::Error, fs, process::Command};
fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args().collect();
    if args.len() != 3 || !matches!(args[1].as_str(), "check" | "emit" | "run") {
        return Err("exer <check|emit|run> file.exer".into());
    }
    let code = exer::compile_file(std::path::Path::new(&args[2]))?;
    match args[1].as_str() {
        "check" => println!("OK"),
        "emit" => print!("{code}"),
        _ => {
            let dir = env::temp_dir().join(format!("exer-{}", std::process::id()));
            fs::create_dir(&dir)?;
            let result = (|| -> Result<(), Box<dyn Error>> {
                let src = dir.join("program.rs");
                let bin = dir.join(format!("program{}", env::consts::EXE_SUFFIX));
                fs::write(&src, code)?;
                if !Command::new("rustc")
                    .args(["--edition=2021", "-O", "-C", "overflow-checks=yes"])
                    .arg(src)
                    .arg("-o")
                    .arg(&bin)
                    .status()?
                    .success()
                {
                    return Err("kompilasi gagal".into());
                }
                if !Command::new(bin).status()?.success() {
                    return Err("program gagal".into());
                }
                Ok(())
            })();
            fs::remove_dir_all(dir)?;
            result?;
        }
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        eprintln!("Exer: {e}");
        std::process::exit(1)
    }
}
