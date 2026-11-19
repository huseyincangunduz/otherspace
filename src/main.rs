/**
 * Otherspace CLI
 *
 * Sinopsis:
 *
 * Otherspace, OMORI oyununu www ile başlayan klasörleri yöneterek mod çakışması olmadan yan modları oynamanıza olanak tanır.
 *
 */
use std::env;
use std::fs;
use std::path::Path;
const INITIAL_PATH: &str = "www_initial";
fn select_www_folder(game_directory: &str, folder_name: &str) {
    let www_dir = Path::new(game_directory).join("www");
    if !www_dir.exists() || !www_dir.is_dir() {
        panic!(
            "👁️ 'www' directory not found or not a directory in {}",
            game_directory
        );
    }
    let target_dir = Path::new(game_directory).join(folder_name);
    if !target_dir.exists() || !target_dir.is_dir() {
        panic!(
            "👁️ Target folder '{}' not found in {}",
            folder_name, game_directory
        );
    }
    let www_initial_dir = Path::new(game_directory).join(INITIAL_PATH);
    if www_dir.exists() && www_dir.is_dir() && !www_dir.is_symlink() && www_initial_dir.exists() {
        panic!("👁️ www_initial directory and www directory both exist. Rename www_initial directory to avoid conflict");
    }

    if www_dir.exists() {
        if www_dir.is_symlink() {
            fs::remove_file(&www_dir).unwrap_or_else(|_| {
                panic!("👁️ Failed to remove existing 'www' symlink or directory")
            });
        } else if (www_dir.is_dir()) {
            fs::rename(&www_dir, Path::new(game_directory).join(INITIAL_PATH)).unwrap_or_else(
                |_| panic!("👁️ Failed to rename existing 'www' directory to 'www_initial'"),
            );
        }
        print!("Target dir: {}", target_dir.display());
        println!();
        std::os::unix::fs::symlink(&folder_name, &www_dir).unwrap_or_else(|_| {
            panic!(
                "👁️ Failed to create symlink from 'www' to '{}'",
                folder_name
            )
        });
        println!("🍉 'www' now points to '{}'", folder_name);
    }
}

/**
 * List all folders starting with 'www' in the specified directory and display their 'mods' subdirectories.
 */
fn list_www_folders(game_directory: &str) {
    if let Ok(entries) = fs::read_dir(game_directory) {
        let www_dir = Path::new(game_directory).join("www");
        let www_is_folder_only: bool;
        // let has_same_name_with_www_initial : bool;
        let active_www_folder: String;

        if !www_dir.exists() {
            panic!("👁️ No 'www' directory found in {}", game_directory);
            // return;
        }
        if !www_dir.is_dir() && !www_dir.is_symlink() {
            panic!(
                "👁️ 'www' is not a directory or symlink in {}. Be sure the game directory is correct.",
                game_directory
            );
            // return;
        }

        // Eğer www klasörü symlink yapılmadıysa
        www_is_folder_only = www_dir.is_dir() && !www_dir.is_symlink();
        active_www_folder = if www_is_folder_only {
            String::from("www")
        } else {
            fs::read_link(&www_dir)
                .unwrap_or_else(|_| Path::new("").to_path_buf())
                .to_string_lossy()
                .to_string()
        };

        for entry in entries {
            if let Ok(entry) = entry {
                let file_name = entry.file_name();
                let file_name_str = file_name.to_string_lossy();
                if file_name_str.starts_with("www") {
                    if file_name_str == "www" {
                        continue;
                    }
                    if file_name_str.eq(INITIAL_PATH) && www_is_folder_only {
                        panic!(
                            "👁️ www_initial directory and www directory exist. Rename www_initial directory to avoid conflict"
                        )
                    }
                    let selected_www = String::eq(&file_name_str.to_string(), &active_www_folder);

                    if entry.file_type().map(|ft| ft.is_dir()).unwrap_or(false) {
                        let is_selected_text = if selected_www {
                            format!(
                                "\x1b[32m{}\x1b[0m <-- this directory has been selected 📸",
                                file_name_str
                            )
                        } else {
                            file_name_str.to_string()
                        };
                        println!("{}", is_selected_text);

                        let mods_directory = Path::new(game_directory)
                            .join(&file_name_str.to_string())
                            .join("mods");
                        // println!("  - {}", mods_directory.to_string_lossy());
                        if mods_directory.exists() && mods_directory.is_dir() {
                            mods_directory
                                .read_dir()
                                .unwrap_or_else(|_| fs::read_dir(".").unwrap())
                                .for_each(|entry| {
                                    if let Ok(entry) = entry {
                                        println!("  - {}", entry.file_name().to_string_lossy());
                                    }
                                });
                        }
                    }
                }
            }
        }
    } else {
        println!(
            "👁️ Failed to read directory: {}. Be sure the game directory is correct.",
            game_directory
        );
    }
}

fn print_help_no_cmd() {
    println!("🍪 Usage: otherspace <subcommand> [options]");
    println!("Subcommands:");
    println!("  help       Show this help message");
    println!("  list       List folders starts with 'www'");
    println!("  select     Select a 'www' folder to use");
    println!("Arguments:");
    println!("  --directory <path>   Specify the OMORI game directory");
}
fn main() {
    println!("🔪 OTHERSPACE 🎻 - OMORI Mod Manager");
    let args: Vec<String> = env::args().collect();

    let mut argument_name = String::from("");
    let mut omori_directory = String::from("");
    for arg in &args[1..] {
        match arg.as_str() {
            "help" => {
                print_help_no_cmd();
                return;
            }
            "list" => {
                println!("Listing folders...");
                if !omori_directory.is_empty() {
                    list_www_folders(&omori_directory);
                } else {
                    println!(
                        "No directory specified. Use --directory <path> to specify the OMORI directory."
                    );
                }
                return;
            }
            "select" => {
                argument_name = String::from("select");
                // println!("Select a 'www' folder...");
                // return;
            }
            "--directory" => {
                argument_name = String::from("--directory");
            }
            _ => {
                if (argument_name == "--directory") {
                    omori_directory = arg.to_string();
                    println!("Directory argument provided: {}", omori_directory);
                    argument_name = String::from("");
                } else if argument_name == "select" {
                    select_www_folder(&omori_directory, arg);
                    return;
                } else {
                    println!("Unknown subcommand: {}", arg);
                }
            }
        }
    }

    // println!("Hello, world!");
}
