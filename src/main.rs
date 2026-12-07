//! sigmaos-xreader — document reader CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_xreader::ReaderRegistry`.
//! Persists to `$XDG_STATE_HOME/sigmaos/readers.json`.

use sigmaos_xreader::{Handler, ReaderRegistry};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{exit, Command};

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/readers.json")
}

fn load() -> ReaderRegistry {
    let path = state_path();
    if path.exists() {
        if let Ok(text) = fs::read_to_string(&path) {
            if let Ok(r) = ReaderRegistry::from_json(&text) {
                return r;
            }
        }
    }
    ReaderRegistry::new()
}

fn save(r: &ReaderRegistry) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    fs::write(&path, r.to_json().map_err(|e| e.to_string())?)
        .map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-xreader <command> [args]");
    eprintln!("commands:");
    eprintln!("  assoc <ext> <command-template>   placeholder: {{file}}");
    eprintln!("  unassoc <ext>");
    eprintln!("  list");
    eprintln!("  get <ext>");
    eprintln!("  which <file>                    resolve handler for a path");
    eprintln!("  open <file>                     launch resolved reader");
    eprintln!("  path");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "assoc" => {
                if args.len() != 3 {
                    return Err("usage: sigmaos-xreader assoc <ext> <command-template>".into());
                }
                let h = Handler::new(&args[1], &args[2]).map_err(|e| e.to_string())?;
                let mut r = load();
                r.add(h).map_err(|e| e.to_string())?;
                save(&r)?;
                println!(
                    ".{} -> {}",
                    args[1].trim_start_matches('.').to_lowercase(),
                    args[2]
                );
            }
            "unassoc" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-xreader unassoc <ext>".into());
                }
                let mut r = load();
                r.remove(&args[1]).map_err(|e| e.to_string())?;
                save(&r)?;
                println!(".{} unassociated", args[1]);
            }
            "list" => {
                let r = load();
                for e in r.exts() {
                    let h = r.get(e).map_err(|e| e.to_string())?;
                    println!(".{:<10} {} ({})", e, h.command, h.reader_name);
                }
                if r.exts().is_empty() {
                    println!("(no handlers)");
                }
            }
            "get" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-xreader get <ext>".into());
                }
                let h = load().get(&args[1]).map_err(|e| e.to_string())?.clone();
                println!("ext: .{}", h.ext);
                println!("command: {}", h.command);
                println!("mimetype: {}", h.mimetype.as_deref().unwrap_or("(none)"));
                println!("reader: {}", h.reader_name);
            }
            "which" | "open" => {
                if args.len() != 2 {
                    return Err(format!("usage: sigmaos-xreader {} <file>", args[0]));
                }
                let path = Path::new(&args[1]);
                let r = load();
                let h = r.for_file(path).map_err(|e| e.to_string())?.clone();
                if args[0] == "which" {
                    println!("{}", h.render(&args[1]));
                } else {
                    let cmdline = h.render(&args[1]);
                    let mut parts = cmdline.split_whitespace();
                    let prog = parts.next().ok_or("empty command")?;
                    let status = Command::new(prog)
                        .args(parts)
                        .status()
                        .map_err(|e| format!("failed to launch {prog}: {e}"))?;
                    exit(status.code().unwrap_or(1));
                }
            }
            "path" => println!("{}", state_path().display()),
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-xreader: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
