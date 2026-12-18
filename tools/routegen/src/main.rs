mod coverage;
mod emit;
mod models;
mod openapi;
mod schema;
mod typescript;

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

const HELP: &str = "vaidcord-routegen [--check | --validate | --openapi | --list | --compare FILE] [--target go|rust|python|typescript|all] [--root DIR] [--schema FILE]
Default: generate all SDK files. --check reports stale files without writing.
--validate checks only the schema. --openapi writes OpenAPI 3.1 JSON to stdout.
--compare FILE rejects removed or changed routes relative to a previous schema.
--list prints methods, verbs and paths. --root selects the repository root.
--schema overrides ROOT/tools/routes.txt. --target applies to generation and checking.";

#[derive(PartialEq, Debug)]
enum Mode {
    Write,
    Check,
    Validate,
    OpenApi,
    List,
    Compare(PathBuf),
}

fn format_source(tool: &str, args: &[&str], input: String) -> Result<String, String> {
    let mut child = Command::new(tool)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot start {tool}: {e}"))?;
    let mut stdin = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    let result = child
        .wait_with_output()
        .map_err(|e| format!("{tool}: {e}"))?;
    let written = writer
        .join()
        .map_err(|_| format!("{tool} input writer failed"))?;
    if !result.status.success() {
        return Err(format!(
            "{tool}: {}",
            String::from_utf8_lossy(&result.stderr)
        ));
    }
    written.map_err(|e| e.to_string())?;
    String::from_utf8(result.stdout).map_err(|e| e.to_string())
}

fn replace(path: &Path, contents: &str) -> io::Result<()> {
    let temp = path.with_extension(format!("routegen-{}.tmp", std::process::id()));
    let mut file = fs::File::create_new(&temp)?;
    let written = file.write_all(contents.as_bytes());
    drop(file);
    let result = written.and_then(|()| fs::rename(&temp, path));
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}

fn run() -> Result<(), String> {
    let mut mode = Mode::Write;
    let mut root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_owned();
    let mut schema_file = None;
    let mut target = "all".to_string();
    let mut args = env::args().skip(1);
    while let Some(flag) = args.next() {
        let mut value = || {
            args.next()
                .ok_or_else(|| format!("missing value after {flag}"))
        };
        let option = match flag.as_str() {
            "--help" | "-h" => {
                println!("{HELP}");
                return Ok(());
            }
            "--root" => {
                root = PathBuf::from(value()?);
                continue;
            }
            "--schema" => {
                schema_file = Some(PathBuf::from(value()?));
                continue;
            }
            "--target" => {
                target = value()?;
                continue;
            }
            "--validate" => Mode::Validate,
            "--openapi" => Mode::OpenApi,
            "--list" => Mode::List,
            "--compare" => Mode::Compare(value()?.into()),
            "--check" => Mode::Check,
            _ => return Err(format!("unknown option {flag}\n{HELP}")),
        };
        if mode != Mode::Write {
            return Err("choose only one mode".into());
        }
        mode = option;
    }
    if !matches!(
        target.as_str(),
        "go" | "rust" | "python" | "typescript" | "all"
    ) {
        return Err(format!("unknown target {target}"));
    }
    let source = schema_file.unwrap_or_else(|| root.join("tools/routes.txt"));
    let text = fs::read_to_string(&source).map_err(|e| format!("{}: {e}", source.display()))?;
    let routes = schema::parse(&text).map_err(|e| format!("{}:\n{e}", source.display()))?;
    let file = source.with_file_name("models.json");
    let models = match fs::read_to_string(&file) {
        Ok(data) => {
            models::parse(&data, &routes).map_err(|e| format!("{}: {e}", file.display()))?
        }
        Err(e)
            if e.kind() == io::ErrorKind::NotFound && source != root.join("tools/routes.txt") =>
        {
            Default::default()
        }
        Err(e) => return Err(format!("{}: {e}", file.display())),
    };
    match mode {
        Mode::Compare(file) => {
            let baseline =
                fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
            let previous =
                schema::parse(&baseline).map_err(|e| format!("{}:\n{e}", file.display()))?;
            let current: std::collections::HashMap<_, _> =
                routes.iter().map(|r| (&r.name, r)).collect();
            let mut issues = Vec::new();
            for old in &previous {
                match current.get(&old.name) {
                    None => issues.push(format!("removed {}", old.name)),
                    Some(new) if *new != old => issues.push(format!("changed {}", old.name)),
                    _ => {}
                }
            }
            if !issues.is_empty() {
                return Err(issues.join("\n"));
            }
            println!(
                "{} unchanged, {} added",
                previous.len(),
                routes.len() - previous.len()
            );
            return Ok(());
        }
        Mode::Validate => {
            println!("{} valid routes", routes.len());
            return Ok(());
        }
        Mode::List => {
            for r in routes {
                println!("{} {} {}", r.name, r.verb, r.path);
            }
            return Ok(());
        }
        Mode::OpenApi => {
            let mut spec = openapi::export(&routes);
            models::enrich(&mut spec, &models, &routes);
            println!("{spec:#}");
            return Ok(());
        }
        _ => {}
    }
    // Finish every formatter before replacing any tracked file.
    let mut outputs = Vec::new();
    let client = root.join("vaidcord-py/src/vaidcord/api_client.py");
    if matches!(target.as_str(), "python" | "all") && client.exists() {
        let source = fs::read_to_string(&client).map_err(|e| e.to_string())?;
        outputs.push((
            "vaidcord-py/src/vaidcord/routes_gen.py",
            emit::python_routes(&routes, &source),
        ));
    }
    if !models.is_empty() && matches!(target.as_str(), "python" | "all") {
        outputs.push((
            "vaidcord-py/src/vaidcord/resources_gen.py",
            models::python(&models, &routes),
        ));
    }
    if target == "all" && !models.is_empty() {
        outputs.push(("tools/RESOURCES.md", models::docs(&models, &routes)));
    }
    let standard = source == root.join("tools/routes.txt");
    let extend = |base: &str, path: &str| -> Result<String, String> {
        if !standard || !root.join(path).exists() {
            return Ok(base.to_owned());
        }
        let extra = fs::read_to_string(root.join(path)).map_err(|e| format!("{path}: {e}"))?;
        Ok(format!("{}\n{extra}", base.trim_end()))
    };
    let go_text = extend(&text, "tools/go-extra.txt")?;
    let go_routes = schema::parse(&go_text)?;
    let ts_routes = schema::parse(&extend(&go_text, "tools/typescript-extra.txt")?)?;
    if target == "typescript" || (target == "all" && root.join("vaidcord-ts").exists()) {
        outputs.push((
            "vaidcord-ts/resources.gen.ts",
            typescript::generate(&ts_routes),
        ));
    }
    if matches!(target.as_str(), "go" | "all") {
        outputs.push((
            "vaidcord-go/resources_gen.go",
            format_source("gofmt", &[], emit::go(&go_routes, &models))?,
        ));
    }
    if matches!(target.as_str(), "rust" | "all") {
        outputs.push((
            "vaidcord-rust/src/resources_gen.rs",
            format_source(
                "rustfmt",
                &["--edition", "2024", "--emit", "stdout"],
                emit::rust(&routes, &models),
            )?,
        ));
        outputs.push((
            "vaidcord-rust/src/resource_calls.in",
            emit::rust_tests(&routes),
        ));
    }
    if target == "all"
        && source == root.join("tools/routes.txt")
        && root.join("tools/discord-v10.txt").exists()
    {
        outputs.push((
            "tools/COVERAGE.md",
            coverage::report(&root, &routes, &go_routes, &ts_routes)?,
        ));
    }
    let mut changed = Vec::new();
    for (file, contents) in outputs {
        let path = root.join(file);
        match fs::read_to_string(&path) {
            Ok(current) if current == contents => continue,
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(format!("{file}: {e}")),
            _ => changed.push((file, path, contents)),
        }
    }
    if mode == Mode::Check && !changed.is_empty() {
        let files = changed.iter().map(|x| x.0).collect::<Vec<_>>().join(", ");
        return Err(format!(
            "stale or missing: {files}. Run cargo run --manifest-path tools/routegen/Cargo.toml --locked"
        ));
    }
    for (file, path, contents) in &changed {
        replace(path, contents).map_err(|e| format!("{file}: {e}"))?;
    }
    println!("{} routes, {} files updated", routes.len(), changed.len());
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
