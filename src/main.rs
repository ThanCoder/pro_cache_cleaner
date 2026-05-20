mod clean_project_app;
mod utils;

use dialoguer::{Select, theme::ColorfulTheme};

use crate::utils::force_clear_screen;

fn main() {
    show_main_menu(true);
}

pub fn show_main_menu(is_clear_screen: bool) {
    if is_clear_screen {
        force_clear_screen();
    }
    let selections = &["Cache Clean Projects App(Flutter,Rust,NodeJs)", "Exit App"];

    // Dialoguer Select ကို သုံးပြီး Dropdown Menu ဆောက်မယ်
    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("MainMenu: Choose App")
        .default(0) // စစချင်းမှာ ပထမဆုံးအလိုင်းကို Highlight ပြထားမယ်
        .items(&selections[..])
        .interact(); // User ဆီက Interaction လက်ခံမယ်

    match selection {
        Ok(index) => match index {
            0 => {
                clean_project_app::run_app();
            }
            1 => {
                // ✨ သတိပြုရန်: Index က 0 ကစလို့ Exit App က 1 ဖြစ်ပါတယ်
                println!("\nProgram Stopped. Bye! 👋");
                // break; // 🚪 loop ထဲကနေ ထွက်ပြီး ပရိုဂရမ်ကို ပိတ်လိုက်မယ်
            }
            _ => unreachable!(),
        },
        Err(_) => {
            println!("Wrong Choice!");
            // break;
        }
    }
}
