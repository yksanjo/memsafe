use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::Path;

const SKIP_DIRS: &[&str] = &["target", "node_modules", "vendor", "dist", "build", "third_party"];

/// Returns (language name, is_memory_safe) for a file extension.
fn language(ext: &str) -> Option<(&'static str, bool)> {
    let r = match ext {
        "rs" => ("Rust", true),
        "go" => ("Go", true),
        "py" => ("Python", true),
        "js" | "mjs" | "cjs" | "jsx" => ("JavaScript", true),
        "ts" | "tsx" => ("TypeScript", true),
        "java" => ("Java", true),
        "kt" => ("Kotlin", true),
        "cs" => ("C#", true),
        "swift" => ("Swift", true),
        "rb" => ("Ruby", true),
        "php" => ("PHP", true),
        "scala" => ("Scala", true),
        "dart" => ("Dart", true),
        "c" => ("C", false),
        "h" => ("C/C++ header", false),
        "cc" | "cpp" | "cxx" | "hpp" => ("C++", false),
        "m" | "mm" => ("Objective-C", false),
        "s" | "asm" => ("Assembly", false),
        _ => return None,
    };
    Some(r)
}

#[derive(Default)]
struct Stats {
    lines: usize,
    files: usize,
}

#[derive(Default)]
struct Scan {
    by_lang: BTreeMap<&'static str, (bool, Stats)>,
    rust_unsafe_mentions: usize,
    rust_unsafe_files: usize,
}

fn walk(dir: &Path, scan: &mut Scan) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let ft = match entry.file_type() {
            Ok(t) => t,
            Err(_) => continue,
        };
        if ft.is_symlink() {
            continue;
        }
        let path = entry.path();
        if ft.is_dir() {
            if name.starts_with('.') || SKIP_DIRS.contains(&name.as_str()) {
                continue;
            }
            walk(&path, scan);
        } else if ft.is_file() {
            let ext = match path.extension().and_then(|e| e.to_str()) {
                Some(e) => e.to_ascii_lowercase(),
                None => continue,
            };
            let (lang, safe) = match language(&ext) {
                Some(l) => l,
                None => continue,
            };
            let bytes = match fs::read(&path) {
                Ok(b) => b,
                Err(_) => continue,
            };
            let text = String::from_utf8_lossy(&bytes);
            let lines = text.lines().filter(|l| !l.trim().is_empty()).count();
            let slot = scan.by_lang.entry(lang).or_insert((safe, Stats::default()));
            slot.1.lines += lines;
            slot.1.files += 1;
            if lang == "Rust" {
                let needles = [
                    concat!("uns", "afe {"),
                    concat!("uns", "afe fn"),
                    concat!("uns", "afe impl"),
                    concat!("uns", "afe trait"),
                    concat!("uns", "afe extern"),
                ];
                let n = text
                    .lines()
                    .filter(|l| !l.trim_start().starts_with("//"))
                    .map(|l| needles.iter().filter(|k| l.contains(*k)).count())
                    .sum::<usize>();
                if n > 0 {
                    scan.rust_unsafe_mentions += n;
                    scan.rust_unsafe_files += 1;
                }
            }
        }
    }
}

fn bar(pct: f64) -> String {
    let filled = (pct / 100.0 * 30.0).round() as usize;
    format!("{}{}", "#".repeat(filled), "-".repeat(30 - filled))
}

fn main() {
    let arg = env::args().nth(1).unwrap_or_else(|| ".".to_string());
    if arg == "-h" || arg == "--help" {
        println!("memsafe [PATH]\nPrints a one-page report of memory-safe vs memory-unsafe code in PATH (default: .).");
        return;
    }
    let root = Path::new(&arg);
    if !root.is_dir() {
        eprintln!("memsafe: {} is not a directory", arg);
        std::process::exit(2);
    }
    let mut scan = Scan::default();
    walk(root, &mut scan);

    let mut safe_lines = 0usize;
    let mut unsafe_lines = 0usize;
    let mut files = 0usize;
    for (safe, st) in scan.by_lang.values() {
        files += st.files;
        if *safe {
            safe_lines += st.lines;
        } else {
            unsafe_lines += st.lines;
        }
    }
    let total = safe_lines + unsafe_lines;

    println!("MEMORY-SAFETY SCAN: {}", arg);
    println!("{} lines of code in {} files (blank lines, vendored and build dirs skipped)\n", total, files);
    if total == 0 {
        println!("No source files in known languages found.");
        return;
    }
    let sp = safe_lines as f64 * 100.0 / total as f64;
    let up = unsafe_lines as f64 * 100.0 / total as f64;
    println!("Memory-safe    [{}] {:5.1}%  {:>9} lines", bar(sp), sp, safe_lines);
    println!("Memory-unsafe  [{}] {:5.1}%  {:>9} lines\n", bar(up), up, unsafe_lines);

    let mut rows: Vec<(&str, bool, usize, usize)> = scan
        .by_lang
        .iter()
        .map(|(l, (s, st))| (*l, *s, st.lines, st.files))
        .collect();
    rows.sort_by_key(|r| std::cmp::Reverse(r.2));
    println!("{:<14} {:>9} {:>7}  Memory-safe?", "Language", "Lines", "Files");
    for (l, s, lines, f) in rows {
        println!("{:<14} {:>9} {:>7}  {}", l, lines, f, if s { "yes" } else { "NO" });
    }
    if scan.rust_unsafe_mentions > 0 {
        println!(
            "\nRust note: {} unsafe blocks/fns/impls found in {} files (rough count).",
            scan.rust_unsafe_mentions, scan.rust_unsafe_files
        );
    }
    println!();
    if unsafe_lines == 0 {
        println!("Result: no memory-unsafe languages found.");
    } else {
        println!(
            "Result: {:.1}% of the code is in languages where one memory bug can become a security hole.",
            up
        );
        println!("CISA and the NSA ask software makers to publish a roadmap for moving this code to memory-safe languages.");
    }
}
