//! Dry-run mode for previewing project generation

use console::{style, Term};
use rust_project_init_core::GeneratorConfig;
use std::io::Write;

/// Preview project generation without creating files
pub fn preview_generation(config: &GeneratorConfig) -> anyhow::Result<()> {
    let term = Term::stdout();
    
    term.write_line(&format!("\n{}", style("🔍 Dry Run - Preview Mode").bold().cyan()))?;
    term.write_line(&format!("{}", style("═".repeat(50)).dim()))?;
    
    // Project info
    term.write_line(&format!("\n{}", style("Project Configuration:").bold()))?;
    term.write_line(&format!("  {} {}", style("Name:").bold(), config.project_name))?;
    term.write_line(&format!("  {} {}", style("Template:").bold(), config.template_id))?;
    term.write_line(&format!("  {} {}", style("Destination:").bold(), config.destination.display()))?;
    
    // File structure preview
    term.write_line(&format!("\n{}", style("Files to be created:").bold()))?;
    term.write_line(&format!("{}", style("─".repeat(50)).dim()))?;
    
    match config.template_id.as_str() {
        "basic" => {
            preview_basic_template(config, &term)?;
        }
        _ => {
            term.write_line(&format!("  {} Unknown template", style("⚠").yellow()))?;
        }
    }
    
    term.write_line(&format!("\n{}", style("─".repeat(50)).dim()))?;
    term.write_line(&format!("{}", style("ℹ No files were created (dry-run mode)").dim()))?;
    term.write_line("")?;
    
    Ok(())
}

fn preview_basic_template(config: &GeneratorConfig, term: &Term) -> anyhow::Result<()> {
    let dest = &config.destination;
    
    term.write_line(&format!("  {} {}/", style("📁").cyan(), dest.display()))?;
    
    match config.template_id.as_str() {
        "basic" => {
            term.write_line(&format!("    {} Cargo.toml", style("📄").green()))?;
            term.write_line(&format!("    {} README.md", style("📄").green()))?;
            term.write_line(&format!("    {} .gitignore", style("📄").green()))?;
            term.write_line(&format!("    {} src/", style("📁").cyan()))?;
            term.write_line(&format!("      {} main.rs", style("📄").green()))?;
        }
        "cli" => {
            term.write_line(&format!("    {} Cargo.toml (with clap)", style("📄").green()))?;
            term.write_line(&format!("    {} README.md", style("📄").green()))?;
            term.write_line(&format!("    {} .gitignore", style("📄").green()))?;
            term.write_line(&format!("    {} src/", style("📁").cyan()))?;
            term.write_line(&format!("      {} main.rs (CLI app)", style("📄").green()))?;
        }
        "library" => {
            term.write_line(&format!("    {} Cargo.toml", style("📄").green()))?;
            term.write_line(&format!("    {} README.md", style("📄").green()))?;
            term.write_line(&format!("    {} .gitignore", style("📄").green()))?;
            term.write_line(&format!("    {} src/", style("📁").cyan()))?;
            term.write_line(&format!("      {} lib.rs (public API)", style("📄").green()))?;
        }
        "rest-api" => {
            term.write_line(&format!("    {} Cargo.toml (with Axum)", style("📄").green()))?;
            term.write_line(&format!("    {} README.md", style("📄").green()))?;
            term.write_line(&format!("    {} .gitignore", style("📄").green()))?;
            term.write_line(&format!("    {} src/", style("📁").cyan()))?;
            term.write_line(&format!("      {} main.rs (REST API server)", style("📄").green()))?;
        }
        "workspace" => {
            term.write_line(&format!("    {} Cargo.toml (workspace)", style("📄").green()))?;
            term.write_line(&format!("    {} README.md", style("📄").green()))?;
            term.write_line(&format!("    {} .gitignore", style("📄").green()))?;
            term.write_line(&format!("    {} crates/", style("📁").cyan()))?;
            term.write_line(&format!("      {} core/ (library)", style("📁").cyan()))?;
            term.write_line(&format!("      {} cli/ (binary)", style("📁").cyan()))?;
        }
        "clean-architecture" => {
            term.write_line(&format!("    {} Cargo.toml", style("📄").green()))?;
            term.write_line(&format!("    {} README.md", style("📄").green()))?;
            term.write_line(&format!("    {} .gitignore", style("📄").green()))?;
            term.write_line(&format!("    {} src/", style("📁").cyan()))?;
            term.write_line(&format!("      {} domain/ (entities, interfaces)", style("📁").cyan()))?;
            term.write_line(&format!("      {} application/ (use cases)", style("📁").cyan()))?;
            term.write_line(&format!("      {} infrastructure/ (implementations)", style("📁").cyan()))?;
            term.write_line(&format!("      {} main.rs", style("📄").green()))?;
        }
        "modular-monolith" => {
            term.write_line(&format!("    {} Cargo.toml", style("📄").green()))?;
            term.write_line(&format!("    {} README.md", style("📄").green()))?;
            term.write_line(&format!("    {} .gitignore", style("📄").green()))?;
            term.write_line(&format!("    {} src/", style("📁").cyan()))?;
            term.write_line(&format!("      {} users/ (user module)", style("📁").cyan()))?;
            term.write_line(&format!("      {} orders/ (order module)", style("📁").cyan()))?;
            term.write_line(&format!("      {} main.rs", style("📄").green()))?;
        }
        _ => {
            term.write_line(&format!("    {} Unknown template structure", style("⚠").yellow()))?;
        }
    }
    
    Ok(())
}

/// Show template details
pub fn show_template_info(template_id: &str) -> anyhow::Result<()> {
    let term = Term::stdout();
    
    term.write_line(&format!("\n{}", style(format!("Template: {}", template_id)).bold().cyan()))?;
    term.write_line(&format!("{}", style("═".repeat(50)).dim()))?;
    
    match template_id {
        "basic" => {
            term.write_line("\n📦 Basic Rust Application")?;
            term.write_line("\nDescription:")?;
            term.write_line("  A minimal Rust executable with Cargo.toml, main.rs,")?;
            term.write_line("  README.md, and .gitignore.")?;
            term.write_line("\nBest for:")?;
            term.write_line("  • Starting new Rust projects from scratch")?;
            term.write_line("  • Learning Rust with a clean slate")?;
            term.write_line("  • Quick prototypes")?;
            term.write_line("\nGenerated structure:")?;
            term.write_line("  project-name/")?;
            term.write_line("  ├── Cargo.toml     (package manifest)")?;
            term.write_line("  ├── README.md      (documentation)")?;
            term.write_line("  ├── .gitignore     (git exclusions)")?;
            term.write_line("  └── src/")?;
            term.write_line("      └── main.rs    (entry point with test)")?;
        }
        _ => {
            term.write_line(&format!("\n{} Template not found", style("✗").red()))?;
        }
    }
    
    term.write_line("")?;
    Ok(())
}
