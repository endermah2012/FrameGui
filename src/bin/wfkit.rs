//! wfkit — headless companion CLI for the FrameGui core.

use std::fmt::Write as _;
use std::process::ExitCode;

use framegui_lib::{assembly, cache, itemdb, model};

fn main() -> ExitCode {
    match run(std::env::args().skip(1)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

struct Args {
    command: Command,
    cache_path: Option<String>,
    key_hex: String,
    iv_hex: String,
    meta_types: Vec<String>,
}

#[derive(PartialEq, Clone, Copy)]
enum Command {
    Report,
    Inventory,
    Assembly,
    Worldstate,
    ItemMeta,
}

fn parse_args(argv: impl Iterator<Item = String>) -> Result<Args, String> {
    let mut args = Args {
        command: Command::Report,
        cache_path: None,
        key_hex: cache::DEFAULT_KEY_HEX.to_string(),
        iv_hex: cache::DEFAULT_IV_HEX.to_string(),
        meta_types: Vec::new(),
    };
    let mut it = argv.peekable();
    if let Some(first) = it.peek() {
        if !first.starts_with('-') {
            let first = it.next().unwrap();
            args.command = match first.as_str() {
                "report" => Command::Report,
                "inventory" => Command::Inventory,
                "assembly" => Command::Assembly,
                "worldstate" => Command::Worldstate,
                "meta" => Command::ItemMeta,
                other => return Err(format!("unknown command '{other}' (see --help)")),
            };
        }
    }
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                std::process::exit(0);
            }
            // `meta` takes trailing positional ItemType arguments.
            _ if args.command == Command::ItemMeta && !arg.starts_with('-') => {
                args.meta_types.push(arg);
            }
            "--cache" => {
                args.cache_path = Some(it.next().ok_or("--cache needs a path")?);
            }
            "--key-hex" => {
                args.key_hex = it.next().ok_or("--key-hex needs a value")?;
            }
            "--iv-hex" => {
                args.iv_hex = it.next().ok_or("--iv-hex needs a value")?;
            }
            other => return Err(format!("unknown argument '{other}' (see --help)")),
        }
    }
    Ok(args)
}

fn run(argv: impl Iterator<Item = String>) -> Result<(), String> {
    let args = parse_args(argv)?;

    if args.command == Command::Worldstate {
        let ws = framegui_lib::worldstate::get(true)?;
        println!("{}", serde_json::to_string_pretty(&ws).map_err(|e| e.to_string())?);
        return Ok(());
    }

    if args.command == Command::ItemMeta {
        let types = args.meta_types.clone();
        if types.is_empty() {
            return Err("meta needs at least one ItemType argument, e.g.\n    wfkit meta /Lotus/Powersuits/Frost/FrostPrime".to_string());
        }
        let metas = itemdb::meta_for(&types);
        for ty in &types {
            match metas.get(ty) {
                Some(m) => {
                    let name = m.name.as_deref().unwrap_or("—");
                    let ru = m.ru.as_deref().unwrap_or("—");
                    let pic = m.pic.as_deref().unwrap_or("—");
                    println!("{ty}\n    en: {name}\n    ru: {ru}\n    pic: {pic}");
                }
                None => println!("{ty}\n    (no metadata found)"),
            }
        }
        return Ok(());
    }

    let loaded = cache::load(args.cache_path.as_deref(), &args.key_hex, &args.iv_hex)
        .map_err(|e| e.to_string())?;
    let root = loaded
        .root
        .as_object()
        .ok_or_else(|| "cache root is not a JSON object".to_string())?;

    let mut out = String::new();
    match args.command {
        Command::Inventory => print_inventory(&loaded.root, &mut out),
        Command::Assembly => print_assembly(root, &mut out),
        _ => {
            print_report(root, &loaded, &mut out);
            out.push('\n');
            print_assembly(root, &mut out);
        }
    }
    println!("{out}");
    Ok(())
}

fn print_help() {
    println!("wfkit - read-only AlecaFrame cache inspector\n");
    println!("USAGE:\n    wfkit [COMMAND] [OPTIONS]\n");
    println!("COMMANDS:");
    println!("    report       Structure overview of the decrypted WorldState (default)");
    println!("    inventory    Structured inventory summary");
    println!("    assembly     Parts / blueprints analysis (what can be assembled)");
    println!("    worldstate   Fetch live worldstate from warframestat.us (cached 2 min)");
    println!("    meta <TYPE>  Look up EN/RU names + icon file for one or more ItemTypes\n");
    println!("OPTIONS:");
    println!("    --cache <PATH>   Path to lastData.dat (default: %LOCALAPPDATA%/AlecaFrame)");
    println!("    --key-hex <HEX>  Override the 32-hex-char AES key");
    println!("    --iv-hex <HEX>   Override the 32-hex-char AES IV");
    println!("    -h, --help       Print this help\n");
    println!("The tool only READS the cache file; it never touches game memory.");
}

fn print_report(root: &serde_json::Map<String, serde_json::Value>, loaded: &cache::DecryptedCache, out: &mut String) {
    let _ = writeln!(out, "cache file : {}", loaded.path.display());
    let _ = writeln!(
        out,
        "ciphertext : {} bytes ({} AES blocks)",
        loaded.ciphertext_len,
        loaded.ciphertext_len / cache::BLOCK_LEN as u64
    );
    if let Some(m) = loaded.modified {
        let _ = writeln!(out, "modified   : unix {m}");
    }
    let _ = writeln!(out, "top-level entries: {}", root.len());
    out.push('\n');
    print_structure(&serde_json::Value::Object(root.clone()), out);
}

/// Compact structure overview: key, type, element count.
fn print_structure(value: &serde_json::Value, out: &mut String) {
    if let serde_json::Value::Object(map) = value {
        for (k, v) in map {
            match v {
                serde_json::Value::Array(a) => {
                    let _ = writeln!(out, "  {k}: array[{}]", a.len());
                }
                serde_json::Value::Object(m) => {
                    let _ = writeln!(out, "  {k}: object{{{}}}", m.len());
                }
                other => {
                    let s = other.to_string();
                    let s: String = if s.chars().count() > 60 {
                        format!("{}...", s.chars().take(57).collect::<String>())
                    } else {
                        s
                    };
                    let _ = writeln!(out, "  {k}: {s}");
                }
            }
        }
    }
}

fn print_assembly(root: &serde_json::Map<String, serde_json::Value>, out: &mut String) {
    let mut report = assembly::analyze(root);
    framegui_lib::enrich_sets(&mut report, &std::collections::HashMap::new());
    let mut shown = 0usize;
    for s in &report.sets {
        // Only sets with something to talk about.
        let any = s.owned
            || s.can_build
            || s.parts.iter().any(|p| p.state != assembly::PartState::Missing);
        if !any {
            continue;
        }
        let mut badges = Vec::new();
        if s.owned {
            badges.push("owned");
        }
        if s.can_build {
            badges.push("can build");
        }
        if s.prime {
            badges.push("prime");
        }
        let badge = if badges.is_empty() {
            String::new()
        } else {
            format!(" ({})", badges.join(", "))
        };
        let _ = writeln!(out, "[{}] {}{}{}", kind_label(&s.kind), s.name,
            s.name_ru.as_deref().map(|r| format!(" «{r}")).unwrap_or_default(),
            badge);
        for p in &s.parts {
            let mark = match p.state {
                assembly::PartState::Owned => "x",
                assembly::PartState::Blueprint => "b",
                assembly::PartState::Missing => " ",
            };
            let count = if p.state == assembly::PartState::Owned {
                format!(" x{}", p.count)
            } else {
                String::new()
            };
            let _ = writeln!(out, "    [{mark}] {}{count}", p.token);
        }
        shown += 1;
    }
    let _ = writeln!(out, "\n{shown} set(s) with owned parts, blueprints or finished items");
}

fn kind_label(k: &assembly::SetKind) -> &'static str {
    match k {
        assembly::SetKind::Warframe => "Warframe",
        assembly::SetKind::Weapon => "Weapon  ",
        assembly::SetKind::Sentinel => "Sentinel",
        assembly::SetKind::Archwing => "Archwing",
        assembly::SetKind::Robot => "Robot   ",
        assembly::SetKind::Zaw => "Zaw     ",
        assembly::SetKind::Kitgun => "Kitgun  ",
        assembly::SetKind::Pet => "Pet     ",
        assembly::SetKind::Amp => "Amp     ",
        assembly::SetKind::Other => "Other   ",
    }
}

fn print_inventory(root: &serde_json::Value, out: &mut String) {
    let inv = model::Inventory::from_root(root).expect("root is an object");
    out.push_str(&inv.report());
}