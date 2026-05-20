use std::{
    fs::{self, read_dir},
    path::PathBuf,
};

use comfy_table::{Attribute, Cell, Color, Table};
use dialoguer::{Select, theme::ColorfulTheme};

use crate::{
    show_main_menu,
    utils::{detect_project_cache, force_clear_screen, format_size, get_root_folder_path},
};

pub struct CacheProject {
    pub project_type: String,
    pub project_path: PathBuf,
    pub size_bytes: u64,
    pub cache_paths: Vec<PathBuf>,
}

pub fn run_app() {
    let mut cache_projects: Vec<CacheProject> = Vec::new();
    let mut total_size_bytes: u64 = 0;

    let root_dir = match get_root_folder_path() {
        Err(err) => {
            println!("Error: {} -> `get_root_folder_path`", err);
            return;
        }
        Ok(path) => path,
    };

    if !root_dir.exists() {
        println!("❌ Error: Not Found!. '{}'", root_dir.display());
        return;
    }

    println!("--- 🔍 Scanning 'project' folder... ---");

    scan_projects_folder(root_dir, &mut cache_projects);

    // --- 📊 တွေ့ရှိသမျှကို Table နဲ့ စပြီး ပြသမည့် အပိုင်း ---
    if cache_projects.is_empty() {
        println!();
        println!("\nℹ️ မီနူးသို့ ပြန်သွားရန် [Enter] ကိုနှိပ်ပါ...");
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).unwrap();
        show_main_menu(false);
        return;
    }
    let mut table = Table::new();
    // ဇယားရဲ့ ခေါင်းစဉ် (Header) ကို အရောင်လေးတွေနဲ့ လှအောင်လုပ်မယ်
    table.set_header(vec![
        Cell::new("Project Name")
            .add_attribute(Attribute::Bold)
            .fg(Color::Cyan),
        Cell::new("Type")
            .add_attribute(Attribute::Bold)
            .fg(Color::Green),
        Cell::new("Cache Size")
            .add_attribute(Attribute::Bold)
            .fg(Color::Yellow),
    ]);

    for project in &cache_projects {
        //set all size
        total_size_bytes += project.size_bytes;

        // Path ထဲကနေ ကွက်တိ Project ဖိုဒါနာမည်ပဲ ယူမယ်
        let folder_name = project
            .project_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Unknown");

        table.add_row(vec![
            Cell::new(folder_name),
            Cell::new(&project.project_type),
            Cell::new(format_size(project.size_bytes)),
        ]);
    }

    // ဇယားကြီးကို Terminal ပေါ် ထုတ်ပြမယ်
    println!("\n{}", table);

    // အောက်ခြေမှာ စုစုပေါင်း ဘယ်လောက်ရှိလဲဆိုတာကို Summary ပြပေးမယ်
    println!("-----------------------------------------");
    println!("📂 Total Projects Found : {}", cache_projects.len());
    println!(
        "🧹 Total Reclaimable Space: {}",
        format_size(total_size_bytes)
    );
    println!("-----------------------------------------");

    // call main menu
    show_go_back_main(&cache_projects);
}

fn show_go_back_main(cache_projects: &Vec<CacheProject>) {
    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Clean Main: Go Back Main Menu")
        .default(0)
        .items(["Clean Project", "Go Main Menu", "Exit"])
        .interact();

    match selection {
        Err(_) => {
            println!("Worng Choose");
        }
        Ok(index) => match index {
            0 => {
                clean_projects(cache_projects);
            }
            1 => {
                show_main_menu(true);
            }
            2 => {
                println!("\nProgram Stopped. Bye! 👋");
            }
            _ => unreachable!(),
        },
    }
}

fn scan_projects_folder(dir: PathBuf, cache_projects: &mut Vec<CacheProject>) {
    if let Ok(entries) = read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();

            if path.is_dir() {
                // လက်ရှိ တွေ့တဲ့ project အရေအတွက်ကို အမှတ်အသားလုပ်ထားမယ်
                let count_before = cache_projects.len();

                detect_project_cache(path.clone(), cache_projects);

                // အကယ်၍ detect_project_cache ထဲမှာ project အသစ် တိုးသွားတယ်ဆိုရင် (ဆိုလိုတာက project တွေ့ခဲ့ရင်)
                // sub-folder တွေကို ထပ်မဝင်တော့ဘဲ skip ဖို့ continue လုပ်မယ်
                if cache_projects.len() > count_before {
                    continue;
                }
                // re scan
                scan_projects_folder(path, cache_projects);
            }
        }
    }
}

fn clean_projects(cache_projects: &Vec<CacheProject>) {
    force_clear_screen();
    println!("---------------🧹 Clean Project ------------------\n");

    for project in cache_projects {
        let project_name = project
            .project_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Unknown");

        println!(
            "📦 Project: {} [{}] Cleaning...",
            project_name, project.project_type
        );

        // ၃။ အဲဒီ Project ထဲမှာ ရှိသမျှ Cache Paths (Multi-path) အားလုံးကို လိုက်ဖျက်မယ်
        for cache_path in &project.cache_paths {
            if cache_path.exists() {
                // တကယ် လှမ်းဖျက်တဲ့ အပိုင်း
                match fs::remove_dir_all(cache_path) {
                    Ok(_) => println!("   ✅ Cleaned -> {}", cache_path.display()),
                    Err(err) => println!(
                        "   ❌ Delete Error -> {} (info: {})",
                        cache_path.display(),
                        err
                    ),
                }
                // println!("Delete Folder: {}", cache_path.display());
            }
        }
        println!(); // စာကြောင်းအလွတ်တစ်ခု ခံပေးတာပါ
    }
    println!("-----------------------------------------------------");
    println!("✨ ကက်ရှ် (Cache) အားလုံးကို အောင်မြင်စွာ ရှင်းလင်းပြီးပါပြီ။");

    // ၄။ အလုပ်လုပ်ပြီးတာနဲ့ တန်းမထွက်ဘဲ User ကို အရင်ဖတ်ခိုင်းပြီးမှ Menu ပြန်သွားမယ်
    println!("\nℹ️ မီနူးသို့ ပြန်သွားရန် [Enter] ကိုနှိပ်ပါ...");
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();

    show_main_menu(false);
}
