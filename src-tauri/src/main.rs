// Prevents additional console window on Windows in release
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};
use tauri::command;
use zip::{write::SimpleFileOptions, CompressionMethod};

// ─── Types ────────────────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FileNode {
    pub name: String,
    pub path: String, // relative to scanned root, forward-slash separated
    pub abs_path: String,
    pub is_dir: bool,
    pub size: Option<u64>,
    pub children: Option<Vec<FileNode>>,
}

#[derive(Deserialize, Debug)]
pub struct ZipRequest {
    pub root_path: String,
    pub selected_paths: Vec<String>,
    pub output_path: String,
    pub exclude_patterns: Vec<String>,
}

#[derive(Serialize, Debug)]
pub struct ZipResult {
    pub output_path: String,
    pub files_zipped: usize,
    pub bytes_zipped: u64,
    pub zip_size: u64,
}

// ─── Glob helpers ─────────────────────────────────────────────────────────────

fn is_excluded(rel_path: &str, patterns: &[String]) -> bool {
    let path = Path::new(rel_path);
    for pattern in patterns {
        let pat = pattern.trim();
        if pat.is_empty() {
            continue;
        }
        for component in path.components() {
            let seg = component.as_os_str().to_string_lossy();
            if glob_match(pat, &seg) {
                return true;
            }
        }
        if glob_match(pat, rel_path) {
            return true;
        }
    }
    false
}

fn glob_match(pattern: &str, text: &str) -> bool {
    let pat: Vec<char> = pattern.chars().collect();
    let txt: Vec<char> = text.chars().collect();
    glob_inner(&pat, &txt)
}

fn glob_inner(pat: &[char], txt: &[char]) -> bool {
    match (pat.first(), txt.first()) {
        (None, None) => true,
        (Some(&'*'), _) => {
            glob_inner(&pat[1..], txt) || (!txt.is_empty() && glob_inner(pat, &txt[1..]))
        }
        (Some(&p), Some(&t)) if p == t => glob_inner(&pat[1..], &txt[1..]),
        _ => false,
    }
}

// ─── Directory scanner ────────────────────────────────────────────────────────

fn scan_dir(dir: &Path, root: &Path) -> Result<Vec<FileNode>, String> {
    let mut entries = fs::read_dir(dir)
        .map_err(|e| format!("Cannot read '{}': {}", dir.display(), e))?
        .filter_map(|e| e.ok())
        .collect::<Vec<_>>();

    entries.sort_by(|a, b| {
        let a_dir = a.metadata().map(|m| m.is_dir()).unwrap_or(false);
        let b_dir = b.metadata().map(|m| m.is_dir()).unwrap_or(false);
        match (a_dir, b_dir) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.file_name().cmp(&b.file_name()),
        }
    });

    let mut nodes = Vec::new();

    for entry in entries {
        let abs = entry.path();
        let Ok(meta) = entry.metadata() else { continue };

        let rel = abs
            .strip_prefix(root)
            .unwrap_or(&abs)
            .to_string_lossy()
            .replace('\\', "/");

        let name = entry.file_name().to_string_lossy().to_string();

        if meta.is_dir() {
            let children = scan_dir(&abs, root).unwrap_or_default();
            nodes.push(FileNode {
                name,
                path: rel,
                abs_path: abs.to_string_lossy().to_string(),
                is_dir: true,
                size: None,
                children: Some(children),
            });
        } else {
            nodes.push(FileNode {
                name,
                path: rel,
                abs_path: abs.to_string_lossy().to_string(),
                is_dir: false,
                size: Some(meta.len()),
                children: None,
            });
        }
    }

    Ok(nodes)
}

// ─── File collection ──────────────────────────────────────────────────────────

fn collect_files(
    nodes: &[FileNode],
    selected: &std::collections::HashSet<String>,
    patterns: &[String],
    out: &mut Vec<(String, String)>, // (abs_path, rel_path)
) {
    for node in nodes {
        if is_excluded(&node.path, patterns) {
            continue;
        }
        if node.is_dir {
            if selected.contains(&node.path) {
                collect_all(&node, patterns, out);
            } else if let Some(children) = &node.children {
                collect_files(children, selected, patterns, out);
            }
        } else if selected.contains(&node.path) {
            out.push((node.abs_path.clone(), node.path.clone()));
        }
    }
}

fn collect_all(node: &FileNode, patterns: &[String], out: &mut Vec<(String, String)>) {
    if node.is_dir {
        if let Some(children) = &node.children {
            for child in children {
                if !is_excluded(&child.path, patterns) {
                    collect_all(child, patterns, out);
                }
            }
        }
    } else {
        out.push((node.abs_path.clone(), node.path.clone()));
    }
}

// ─── Tauri commands ───────────────────────────────────────────────────────────

#[command]
fn scan_directory(path: String) -> Result<Vec<FileNode>, String> {
    let root = PathBuf::from(&path);
    if !root.is_dir() {
        return Err(format!("'{}' is not a directory", path));
    }
    scan_dir(&root, &root)
}

#[command]
async fn create_zip(request: ZipRequest) -> Result<ZipResult, String> {
    let root = PathBuf::from(&request.root_path);
    let tree = scan_dir(&root, &root)?;

    let selected: std::collections::HashSet<String> = request.selected_paths.into_iter().collect();

    let mut file_entries: Vec<(String, String)> = Vec::new();
    collect_files(
        &tree,
        &selected,
        &request.exclude_patterns,
        &mut file_entries,
    );

    if file_entries.is_empty() {
        return Err("No files matched the selection (all may be excluded by patterns).".into());
    }

    let output_path = PathBuf::from(&request.output_path);
    if let Some(parent) = output_path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Cannot create output directory: {}", e))?;
    }

    let file =
        fs::File::create(&output_path).map_err(|e| format!("Cannot create zip file: {}", e))?;

    let mut zip = zip::ZipWriter::new(file);

    // zip 2.x: SimpleFileOptions replaces the old FileOptions builder
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Bzip2)
        .compression_level(Some(6))
        .unix_permissions(0o644);

    let mut bytes_zipped: u64 = 0;
    let mut files_zipped: usize = 0;
    let mut buf = Vec::new();

    for (abs, rel) in &file_entries {
        let mut f = match fs::File::open(abs) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("Skipping {}: {}", abs, e);
                continue;
            }
        };
        buf.clear();
        if let Err(e) = f.read_to_end(&mut buf) {
            eprintln!("Skipping {}: {}", abs, e);
            continue;
        }

        zip.start_file(rel.as_str(), options)
            .map_err(|e| format!("Zip error on '{}': {}", rel, e))?;
        zip.write_all(&buf)
            .map_err(|e| format!("Write error on '{}': {}", rel, e))?;

        bytes_zipped += buf.len() as u64;
        files_zipped += 1;
    }

    zip.finish()
        .map_err(|e| format!("Failed to finalise zip: {}", e))?;

    let zip_size = fs::metadata(&output_path).map(|m| m.len()).unwrap_or(0);

    Ok(ZipResult {
        output_path: output_path.to_string_lossy().to_string(),
        files_zipped,
        bytes_zipped,
        zip_size,
    })
}

#[command]
fn default_zip_name(folder_name: String) -> String {
    let now = chrono::Local::now();
    format!(
        "{} {}.bak.zip",
        now.format("%Y%m%d"),
        sanitise(&folder_name)
    )
}

fn sanitise(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

// ─── Entry point ──────────────────────────────────────────────────────────────

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            scan_directory,
            create_zip,
            default_zip_name,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
