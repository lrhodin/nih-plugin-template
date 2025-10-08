use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    
    if args.len() >= 2 && args[1] == "dev-sign" {
        if args.len() < 3 {
            eprintln!("Usage: cargo xtask dev-sign <plugin-name>");
            eprintln!();
            eprintln!("Signs plugin bundles for development use on macOS.");
            eprintln!("This removes quarantine attributes and applies ad-hoc code signing.");
            eprintln!("Also creates symlinks in ~/Library/Audio/Plug-Ins/");
            eprintln!();
            eprintln!("Example:");
            eprintln!("  cargo xtask dev-sign nih_plug_template");
            std::process::exit(1);
        }
        let plugin_name = &args[2];
        dev_sign_plugin(plugin_name)?;
    } else {
        // Delegate to the original nih-plug xtask for other commands
        nih_plug_xtask::main()?;
    }
    
    Ok(())
}

fn dev_sign_plugin(plugin_name: &str) -> Result<(), Box<dyn std::error::Error>> {
    println!("🔧 Setting up development signing for plugin: {}", plugin_name);
    
    // Get the plugin display name from bundler.toml
    let plugin_display_name = get_plugin_display_name(plugin_name)?;
    println!("📦 Plugin display name: {}", plugin_display_name);
    
    // Define plugin paths
    let target_dir = Path::new("target/bundled");
    let clap_path = target_dir.join(format!("{}.clap", plugin_display_name));
    let vst3_path = target_dir.join(format!("{}.vst3", plugin_display_name));
    
    let mut processed_plugins = Vec::new();
    
    // Process CLAP plugin if it exists
    if clap_path.exists() {
        println!("🎵 Found CLAP plugin: {}", clap_path.display());
        sign_plugin_bundle(&clap_path)?;
        create_plugin_symlink(&clap_path, "CLAP")?;
        processed_plugins.push("CLAP");
    }
    
    // Process VST3 plugin if it exists
    if vst3_path.exists() {
        println!("🎵 Found VST3 plugin: {}", vst3_path.display());
        sign_plugin_bundle(&vst3_path)?;
        create_plugin_symlink(&vst3_path, "VST3")?;
        processed_plugins.push("VST3");
    }
    
    if processed_plugins.is_empty() {
        return Err(format!(
            "❌ No plugin bundles found for '{}' in {}. Make sure to run 'cargo xtask bundle {} --release' first.",
            plugin_display_name,
            target_dir.display(),
            plugin_name
        ).into());
    }
    
    println!("✅ Successfully signed and linked {} plugin(s): {}", 
             processed_plugins.len(), 
             processed_plugins.join(", "));
    println!("🎉 Plugin(s) are now ready for development use in your DAW!");
    
    Ok(())
}

fn get_plugin_display_name(plugin_name: &str) -> Result<String, Box<dyn std::error::Error>> {
    let bundler_toml = fs::read_to_string("bundler.toml")?;
    
    // Parse bundler.toml to find the display name
    for line in bundler_toml.lines() {
        let line = line.trim();
        if line.starts_with('[') && line.ends_with(']') {
            let section_name = &line[1..line.len()-1];
            if section_name == plugin_name {
                // Look for the name field in the next few lines
                let lines: Vec<&str> = bundler_toml.lines().collect();
                if let Some(section_start) = lines.iter().position(|&l| l.trim() == line) {
                    for i in (section_start + 1)..lines.len() {
                        let current_line = lines[i].trim();
                        if current_line.starts_with('[') && current_line.ends_with(']') {
                            break; // Next section found
                        }
                        if current_line.starts_with("name = \"") && current_line.ends_with('"') {
                            let name = &current_line[8..current_line.len()-1];
                            return Ok(name.to_string());
                        }
                    }
                }
            }
        }
    }
    
    // Fallback: convert kebab-case to Title Case
    Ok(plugin_name
        .split('-')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase(),
            }
        })
        .collect::<Vec<_>>()
        .join(" "))
}

fn sign_plugin_bundle(plugin_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    println!("🔐 Signing plugin bundle: {}", plugin_path.display());
    
    // Remove quarantine attributes
    let output = Command::new("xattr")
        .args(&["-d", "com.apple.quarantine"])
        .arg(plugin_path)
        .output();
    
    match output {
        Ok(_) => println!("  ✓ Removed quarantine attributes"),
        Err(_) => println!("  ⚠ Could not remove quarantine attributes (may not exist)"),
    }
    
    // Apply ad-hoc code signing
    let output = Command::new("codesign")
        .args(&["--sign", "-", "--force"])
        .arg(plugin_path)
        .output()?;
    
    if !output.status.success() {
        return Err(format!(
            "❌ Code signing failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ).into());
    }
    
    println!("  ✓ Applied ad-hoc code signing");
    Ok(())
}

fn create_plugin_symlink(plugin_path: &Path, plugin_type: &str) -> Result<(), Box<dyn std::error::Error>> {
    let home_dir = env::var("HOME")?;
    let plugin_dir = PathBuf::from(home_dir)
        .join("Library")
        .join("Audio")
        .join("Plug-Ins")
        .join(plugin_type);
    
    // Create the plugin directory if it doesn't exist
    fs::create_dir_all(&plugin_dir)?;
    
    let symlink_path = plugin_dir.join(plugin_path.file_name().unwrap());
    
    // Remove existing symlink if it exists
    if symlink_path.exists() || symlink_path.is_symlink() {
        fs::remove_file(&symlink_path)?;
    }
    
    // Convert to absolute path for the symlink target
    let absolute_plugin_path = plugin_path.canonicalize()?;
    
    // Create the symlink with absolute path
    std::os::unix::fs::symlink(&absolute_plugin_path, &symlink_path)?;
    
    println!("  ✓ Created symlink: {} -> {}", 
             symlink_path.display(), 
             absolute_plugin_path.display());
    
    Ok(())
}
