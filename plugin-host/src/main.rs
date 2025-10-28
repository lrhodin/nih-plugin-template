use anyhow::Result;
use clap::{Parser, Subcommand};
use log::info;
use plugin_host::host::PluginHost;
use plugin_host::testing::TestRunner;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "plugin-host")]
#[command(about = "A simple VST3/CLAP plugin host for testing and development")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Load and test a plugin
    Test {
        /// Path to the plugin file (.vst3 or .clap)
        plugin_path: PathBuf,
        /// Input audio file (optional, generates sine wave if not provided)
        input_file: Option<PathBuf>,
        /// Output audio file (optional, plays through speakers if not provided)
        output_file: Option<PathBuf>,
        /// Test duration in seconds
        #[arg(short, long, default_value = "5.0")]
        duration: f64,
    },
    /// Run automated validation tests
    Validate {
        /// Path to the plugin file
        plugin_path: PathBuf,
        /// Output directory for test results
        #[arg(short, long, default_value = "./test-results")]
        output_dir: PathBuf,
    },
    /// Interactive development mode
    Dev {
        /// Path to the plugin file
        plugin_path: PathBuf,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    
    let cli = Cli::parse();
    
    match cli.command {
        Commands::Test { plugin_path, input_file, output_file, duration } => {
            info!("Testing plugin: {:?}", plugin_path);
            let mut host = PluginHost::new()?;
            host.load_plugin(&plugin_path).await?;
            
            let mut test_runner = TestRunner::new(host);
            test_runner.run_basic_test(input_file, output_file, duration).await?;
        }
        Commands::Validate { plugin_path, output_dir } => {
            info!("Validating plugin: {:?}", plugin_path);
            let mut host = PluginHost::new()?;
            host.load_plugin(&plugin_path).await?;
            
            let mut test_runner = TestRunner::new(host);
            test_runner.run_validation_tests(&output_dir).await?;
        }
        Commands::Dev { plugin_path } => {
            info!("Starting development mode for plugin: {:?}", plugin_path);
            let mut host = PluginHost::new()?;
            host.load_plugin(&plugin_path).await?;
            
            // Interactive mode would go here
            info!("Development mode not yet implemented");
        }
    }
    
    Ok(())
}