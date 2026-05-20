use std::{path::PathBuf, process::Command};

use crate::clean_project_app::CacheProject;

pub fn get_root_folder_path() -> Result<PathBuf, String> {
    let folder_name = "projects";
    let home_dir = match dirs::home_dir() {
        Some(path) => path,
        None => {
            return Err("Error: Not Found Home Dir".to_string());
        }
    };
    let full_path = home_dir.join(folder_name);
    return Ok(full_path);
    // return Ok(PathBuf::from("/home/thancoder/projects/flutter_projects"));
}

pub fn detect_project_cache(path: PathBuf, cache_projects: &mut Vec<CacheProject>) {
    let mut found_caches: Vec<PathBuf> = Vec::new();
    let mut proj_type = "Unknown";
    let mut is_flutter = false;

    // --- Flutter / Dart Project မျိုးဆိုရင် (Multi-path စစ်ဆေးခြင်း) ---
    // Flutter မှာ .dart_tool/ ရော build/ ရော ရှိနိုင်ပါတယ်
    let flutter_indicators = vec![".dart_tool", "build"];

    for cache_name in flutter_indicators {
        let potential_cache = path.join(cache_name);
        if potential_cache.is_dir() {
            found_caches.push(potential_cache);
            is_flutter = true;
        }
    }

    if is_flutter {
        proj_type = "Flutter";
        if path.join("example").is_dir() {
            detect_project_cache(path.join("example"), cache_projects);
        }
    }
    if !is_flutter {
        if path.join("target").is_dir() {
            found_caches.push(path.join("target"));
            proj_type = "Rust";
        } else if path.join("node_modules").is_dir() {
            found_caches.push(path.join("node_modules"));
            proj_type = "Node.js";
        }
    }
    if !found_caches.is_empty() {
        let mut pro_cache_size = 0;
        for chache_path in &found_caches {
            pro_cache_size += fs_extra::dir::get_size(chache_path).unwrap_or(0);
        }
        cache_projects.push(CacheProject {
            project_type: proj_type.to_string(),
            project_path: path,
            size_bytes: pro_cache_size,
            cache_paths: found_caches,
        });
    }
}

pub fn format_size(bytes: u64) -> String {
    let kb = bytes as f64 / 1024.0;
    let mb = kb / 1024.0;
    let gb = mb / 1024.0;

    if gb >= 1.0 {
        format!("{:.2} GB", gb)
    } else if mb >= 1.0 {
        format!("{:.2} MB", mb)
    } else if kb >= 1.0 {
        format!("{:.2} KB", kb)
    } else {
        format!("{} Bytes", bytes)
    }
}

/// OS အလိုက် Terminal Screen ကို အသေအချာ ပြောင်စင်အောင် ရှင်းပေးမည့် Function
pub fn force_clear_screen() {
    if cfg!(target_os = "windows") {
        // Windows ဖြစ်ရင် 'cls' command ကို ခေါ်မယ်
        let _ = Command::new("cmd").args(["/C", "cls"]).status();
    } else {
        // Mac သို့မဟုတ် Linux ဖြစ်ရင် 'clear' command ကို ခေါ်မယ်
        let _ = Command::new("clear").status();
    }
}
