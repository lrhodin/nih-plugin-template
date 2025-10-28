use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    
    if args.len() >= 2 && args[1] == "dev-sign" {
        let plugin_name = if args.len() >= 3 {
            args[2].clone()
        } else {
            // Auto-detect plugin name from Cargo.toml
            match get_plugin_name_from_cargo_toml() {
                Ok(name) => {
                    println!("🔍 Auto-detected plugin name: {}", name);
                    name
                }
                Err(e) => {
                    eprintln!("❌ Could not auto-detect plugin name: {}", e);
                    eprintln!();
                    eprintln!("Usage: cargo xtask dev-sign [plugin-name]");
                    eprintln!();
                    eprintln!("Signs plugin bundles for development use on macOS.");
                    eprintln!("This removes quarantine attributes and applies ad-hoc code signing.");
                    eprintln!("Also creates symlinks in ~/Library/Audio/Plug-Ins/");
                    eprintln!();
                    eprintln!("If no plugin name is provided, it will be auto-detected from Cargo.toml.");
                    eprintln!();
                    eprintln!("Example:");
                    eprintln!("  cargo xtask dev-sign");
                    eprintln!("  cargo xtask dev-sign nih_plug_template");
                    std::process::exit(1);
                }
            }
        };
        dev_sign_plugin(&plugin_name)?;
    } else if args.len() >= 2 && args[1] == "test-plugin" {
        let plugin_name = if args.len() >= 3 {
            args[2].clone()
        } else {
            // Auto-detect plugin name from Cargo.toml
            match get_plugin_name_from_cargo_toml() {
                Ok(name) => {
                    println!("🔍 Auto-detected plugin name: {}", name);
                    name
                }
                Err(e) => {
                    eprintln!("❌ Could not auto-detect plugin name: {}", e);
                    eprintln!();
                    eprintln!("Usage: cargo xtask test-plugin [plugin-name]");
                    eprintln!();
                    eprintln!("Tests the built plugin using the plugin host.");
                    eprintln!("This runs comprehensive validation tests on the plugin.");
                    eprintln!();
                    eprintln!("If no plugin name is provided, it will be auto-detected from Cargo.toml.");
                    eprintln!();
                    eprintln!("Example:");
                    eprintln!("  cargo xtask test-plugin");
                    eprintln!("  cargo xtask test-plugin nih_plug_template");
                    std::process::exit(1);
                }
            }
        };
        test_plugin(&plugin_name)?;
    } else if args.len() >= 2 && args[1] == "dev-build" {
        let plugin_name = if args.len() >= 3 {
            args[2].clone()
        } else {
            // Auto-detect plugin name from Cargo.toml
            match get_plugin_name_from_cargo_toml() {
                Ok(name) => {
                    println!("🔍 Auto-detected plugin name: {}", name);
                    name
                }
                Err(e) => {
                    eprintln!("❌ Could not auto-detect plugin name: {}", e);
                    eprintln!();
                    eprintln!("Usage: cargo xtask dev-build [plugin-name]");
                    eprintln!();
                    eprintln!("Builds and signs plugin bundles for development use on macOS.");
                    eprintln!("This combines 'cargo xtask bundle <plugin-name> --release' and 'cargo xtask dev-sign <plugin-name>'");
                    eprintln!("into a single convenient command.");
                    eprintln!();
                    eprintln!("If no plugin name is provided, it will be auto-detected from Cargo.toml.");
                    eprintln!();
                    eprintln!("Example:");
                    eprintln!("  cargo xtask dev-build");
                    eprintln!("  cargo xtask dev-build nih_plug_template");
                    std::process::exit(1);
                }
            }
        };
        dev_build_plugin(&plugin_name)?;
    } else {
        // Delegate to the original nih-plug xtask for other commands
        nih_plug_xtask::main()?;
    }
    
    Ok(())
}

fn get_plugin_name_from_cargo_toml() -> Result<String, Box<dyn std::error::Error>> {
    let cargo_toml = fs::read_to_string("Cargo.toml")?;
    
    // Parse Cargo.toml to find the package name
    for line in cargo_toml.lines() {
        let line = line.trim();
        if line.starts_with("name = \"") && line.ends_with('"') {
            let name = &line[8..line.len()-1];
            return Ok(name.to_string());
        }
    }
    
    Err("Could not find 'name' field in Cargo.toml".into())
}

fn dev_build_plugin(plugin_name: &str) -> Result<(), Box<dyn std::error::Error>> {
    println!("🚀 Building and signing plugin for development: {}", plugin_name);
    println!();
    
    // Step 1: Build the plugin
    println!("📦 Building plugin bundle...");
    let build_output = Command::new("cargo")
        .args(&["xtask", "bundle", plugin_name, "--release"])
        .output()?;
    
    if !build_output.status.success() {
        eprintln!("❌ Build failed:");
        eprintln!("{}", String::from_utf8_lossy(&build_output.stderr));
        return Err("Build failed".into());
    }
    
    println!("✅ Plugin bundle built successfully!");
    println!();
    
    // Step 2: Sign the plugin
    println!("🔐 Signing plugin for development...");
    dev_sign_plugin(plugin_name)?;
    
    println!();
    println!("🎉 Plugin built and signed successfully!");
    println!("   Your plugin is ready for development use in your DAW!");
    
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

fn test_plugin(plugin_name: &str) -> Result<(), Box<dyn std::error::Error>> {
    println!("🧪 Testing plugin: {}", plugin_name);
    println!();
    
    // Get the plugin display name from bundler.toml
    let plugin_display_name = get_plugin_display_name(plugin_name)?;
    println!("📦 Plugin display name: {}", plugin_display_name);
    
    // Define plugin paths
    let target_dir = Path::new("target/bundled");
    let vst3_path = target_dir.join(format!("{}.vst3", plugin_display_name));
    
    // Check if VST3 plugin exists
    if !vst3_path.exists() {
        return Err(format!(
            "❌ VST3 plugin not found: {}. Make sure to run 'cargo xtask bundle {} --release' first.",
            vst3_path.display(),
            plugin_name
        ).into());
    }
    
    println!("🎵 Found VST3 plugin: {}", vst3_path.display());
    
    // Run the plugin host validation
    println!("🚀 Running plugin host validation...");
    let output = Command::new("cargo")
        .args(&["run", "--package", "plugin-host", "--", "validate", vst3_path.to_str().unwrap()])
        .output()?;
    
    if !output.status.success() {
        eprintln!("❌ Plugin validation failed:");
        eprintln!("{}", String::from_utf8_lossy(&output.stderr));
        return Err("Plugin validation failed".into());
    }
    
    println!("✅ Plugin validation completed successfully!");
    println!("{}", String::from_utf8_lossy(&output.stdout));
    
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

    let dest_path = plugin_dir.join(plugin_path.file_name().unwrap());

    // Remove existing plugin if it exists (symlink or copy)
    if dest_path.exists() || dest_path.is_symlink() {
        if dest_path.is_dir() {
            fs::remove_dir_all(&dest_path)?;
        } else {
            fs::remove_file(&dest_path)?;
        }
    }

    // Copy the plugin bundle recursively instead of symlinking
    // This prevents quarantine attributes from propagating
    copy_dir_all(plugin_path, &dest_path)?;

    // Clear any quarantine attributes on the copy
    let _ = Command::new("xattr")
        .args(&["-cr", dest_path.to_str().unwrap()])
        .output();

    // Re-sign the copied plugin
    let _ = Command::new("codesign")
        .args(&["--force", "--deep", "--sign", "-"])
        .arg(&dest_path)
        .output();

    println!("  ✓ Copied and signed plugin to: {}", dest_path.display());

    Ok(())
}

// Helper function to recursively copy directories
fn copy_dir_all(src: &Path, dst: &Path) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(&dst)?;

    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let src_path = entry.path();
        let dst_path = dst.join(entry.file_name());

        if ty.is_dir() {
            copy_dir_all(&src_path, &dst_path)?;
        } else {
            fs::copy(&src_path, &dst_path)?;
        }
    }

    Ok(())
}
