use std::{env, error::Error, fmt::Write, fs, path::Path};

fn generate() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/solutions");
    let pattern = root.join("*/*.rs");

    let (mut mods, mut table, mut benches) = (String::new(), String::new(), String::new());
    for path in glob::glob(pattern.to_str().ok_or("non-utf8 path")?)? {
        let path = path?;
        let relative = path.strip_prefix(&root)?.to_str().ok_or("non-utf8 path")?;
        let (year, day) = relative
            .trim_end_matches(".rs")
            .split_once('/')
            .ok_or("bad path")?;
        let name = format!("y{year}_d{day}");
        writeln!(mods, "#[path = {path:?}] mod {name};")?;
        writeln!(table, "({name}::YEAR, {name}::DAY, {name}::run as fn()),")?;
        writeln!(benches, "{name}::bench,")?;
    }

    let out_dir = env::var("OUT_DIR")?;
    let out = Path::new(&out_dir);
    let solutions =
        format!("static SOLUTIONS: &[(u16, advent_of_code::template::Day, fn())] = &[\n{table}];");
    let benches = format!(
        "static BENCHES: &[fn(&mut advent_of_code::template::bench::Criterion)] = &[\n{benches}];"
    );
    fs::write(out.join("modules.rs"), mods)?;
    fs::write(out.join("solutions.rs"), solutions)?;
    fs::write(out.join("benches.rs"), benches)?;
    Ok(())
}

fn main() {
    println!("cargo:rerun-if-changed=src/solutions");
    generate().expect("failed to generate solutions table");
}
