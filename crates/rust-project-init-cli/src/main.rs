mod error;
mod interactive;
mod preview;

use clap::{Parser, Subcommand};
use console::style;
use error::Result;
use interactive::InteractivePrompt;
use rust_project_init_core::{Generator, GeneratorConfig};
use std::path::PathBuf;

/// Generate Rust project templates
#[derive(Parser)]
#[command(name = "rust-project-init")]
#[command(version)]
#[command(
    about = "Generate Rust project templates",
    long_about = "A tool to generate consistent Rust project structures from templates.\n\n\
    Examples:\n  \
    # Interactive mode\n  \
    rust-project-init new\n\n  \
    # Non-interactive with arguments\n  \
    rust-project-init generate --name my_app --template basic\n\n  \
    # Dry run to preview\n  \
    rust-project-init generate --name my_app --template basic --dry-run\n\n  \
    # Show template details\n  \
    rust-project-init info basic"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new project (interactive mode)
    #[command(alias = "init")]
    New,

    /// Generate a new project from a template (non-interactive)
    Generate {
        /// Project name (must follow Rust package naming rules)
        #[arg(long, short = 'n')]
        name: String,

        /// Template to use
        #[arg(long, short = 't')]
        template: String,

        /// Destination path (default: ./<project-name>)
        #[arg(long, short = 'p')]
        path: Option<PathBuf>,

        /// Dry run - preview without creating files
        #[arg(long)]
        dry_run: bool,

        /// Force overwrite if destination exists
        #[arg(long, short = 'f')]
        force: bool,
    },

    /// List available templates
    List,

    /// Show detailed information about a template
    Info {
        /// Template ID to show info for
        template: String,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let generator = Generator::new();

    match cli.command {
        Commands::New => {
            // Interactive mode
            let prompt = InteractivePrompt::new(generator);
            let config = prompt.run()?;

            // Show preview
            preview::preview_generation(&config)?;

            // Generate
            generate_project(&Generator::new(), &config, false)?;
        }

        Commands::Generate {
            name,
            template,
            path,
            dry_run,
            force,
        } => {
            let destination = path.unwrap_or_else(|| PathBuf::from(&name));
            let config = GeneratorConfig::new(name, template, destination);

            if dry_run {
                // Dry run mode - preview only
                preview::preview_generation(&config)?;
                println!(
                    "{}",
                    style("To generate the project, run without --dry-run").dim()
                );
            } else {
                // Check destination before generating
                if !force {
                    check_destination_conflict(&config)?;
                }

                // Generate project
                generate_project(&generator, &config, force)?;
            }
        }

        Commands::List => {
            list_templates(&generator)?;
        }

        Commands::Info { template } => {
            preview::show_template_info(&template)?;
        }
    }

    Ok(())
}

fn generate_project(generator: &Generator, config: &GeneratorConfig, force: bool) -> Result<()> {
    // Handle force mode - remove validation for force overwrite
    if force {
        println!(
            "{}",
            style("⚠ Force mode: existing files may be overwritten")
                .yellow()
                .bold()
        );
    }

    match generator.generate(config) {
        Ok(project) => {
            println!(
                "\n{} {}",
                style("✓").green().bold(),
                style("Project created successfully!").green().bold()
            );
            println!("\n📁 Location: {}", style(project.path.display()).cyan());
            println!("\n📋 Next steps:");
            println!("  {} {}", style("$").dim(), style(format!("cd {}", project.path.display())).cyan());
            println!("  {} {}", style("$").dim(), style("cargo check").cyan());
            println!("  {} {}", style("$").dim(), style("cargo run").cyan());
            println!();
            Ok(())
        }
        Err(e) => {
            eprintln!("\n{} {}", style("✗").red().bold(), style("Error:").red().bold());
            eprintln!("  {}", e);
            eprintln!();
            
            // Provide helpful suggestions based on error type
            if e.to_string().contains("Invalid project name") {
                eprintln!("{}", style("💡 Tip:").yellow());
                eprintln!("  Project names must:");
                eprintln!("  • Start with a letter or underscore");
                eprintln!("  • Contain only letters, numbers, underscores, and hyphens");
                eprintln!("  • Follow Cargo package naming rules");
                eprintln!();
            } else if e.to_string().contains("not empty") {
                eprintln!("{}", style("💡 Tip:").yellow());
                eprintln!("  Use --force to overwrite existing files");
                eprintln!("  Or choose a different destination with --path");
                eprintln!();
            }
            
            std::process::exit(1);
        }
    }
}

fn check_destination_conflict(config: &GeneratorConfig) -> Result<()> {
    if config.destination.exists() {
        if config.destination.is_dir() {
            let entries: Vec<_> = std::fs::read_dir(&config.destination)?
                .filter_map(|e| e.ok())
                .collect();

            if !entries.is_empty() {
                eprintln!(
                    "\n{} {}",
                    style("⚠").yellow().bold(),
                    style("Destination directory is not empty").yellow()
                );
                eprintln!("  Path: {}", config.destination.display());
                eprintln!("\n{}", style("Options:").bold());
                eprintln!("  • Use a different path: --path <new-path>");
                eprintln!("  • Force overwrite: --force");
                eprintln!("  • Remove the directory manually");
                eprintln!();
                anyhow::bail!("Destination not empty");
            }
        } else {
            eprintln!(
                "\n{} {}",
                style("✗").red().bold(),
                style("Destination exists and is not a directory").red()
            );
            eprintln!("  Path: {}", config.destination.display());
            eprintln!();
            anyhow::bail!("Invalid destination");
        }
    }
    Ok(())
}

fn list_templates(generator: &Generator) -> Result<()> {
    println!("\n{}", style("Available Templates").bold().cyan());
    println!("{}", style("═".repeat(60)).dim());

    for template in generator.list_templates() {
        println!("\n{} {}", style("●").cyan(), style(&template.name).bold());
        println!("  {} {}", style("ID:").dim(), template.id);
        println!("  {} {}", style("Description:").dim(), template.description);
        println!(
            "  {} rust-project-init generate --name myapp --template {}",
            style("Usage:").dim(),
            template.id
        );
    }

    println!("\n{}", style("═".repeat(60)).dim());
    println!(
        "\n{} Use {} to see detailed information about a template",
        style("💡").yellow(),
        style("rust-project-init info <template>").cyan()
    );
    println!();

    Ok(())
}
