use anyhow::Result;
use log::info;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone)]
pub struct ValidationResult {
    pub test_name: String,
    pub passed: bool,
    pub message: String,
    pub duration_ms: u64,
}

#[derive(Serialize, Deserialize)]
pub struct ValidationReport {
    pub plugin_path: String,
    pub timestamp: String,
    pub results: Vec<ValidationResult>,
    pub overall_passed: bool,
}

pub struct ValidationSuite {
    results: Vec<ValidationResult>,
}

impl ValidationSuite {
    pub fn new() -> Self {
        Self {
            results: Vec::new(),
        }
    }
    
    pub fn add_result(&mut self, test_name: String, passed: bool, message: String, duration_ms: u64) {
        self.results.push(ValidationResult {
            test_name,
            passed,
            message,
            duration_ms,
        });
    }
    
    pub fn generate_report(&self, plugin_path: &PathBuf) -> ValidationReport {
        let overall_passed = self.results.iter().all(|r| r.passed);
        
        ValidationReport {
            plugin_path: plugin_path.to_string_lossy().to_string(),
            timestamp: chrono::Utc::now().to_rfc3339(),
            results: self.results.clone(),
            overall_passed,
        }
    }
    
    pub fn save_report(&self, plugin_path: &PathBuf, output_dir: &PathBuf) -> Result<()> {
        let report = self.generate_report(plugin_path);
        let report_path = output_dir.join("validation_report.json");
        
        let json = serde_json::to_string_pretty(&report)?;
        std::fs::write(&report_path, json)?;
        
        info!("Validation report saved to: {:?}", report_path);
        Ok(())
    }
}