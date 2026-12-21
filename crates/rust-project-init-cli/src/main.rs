use clap::{Parser, Subcommand};
use rust_project_init_core::{Generator, GeneratorConfig};
use std::path::PathBuf;

/// Generate Rust project templates
#[derive(Parser)]
#[command(name = "rust-project-init")]
#[command(version)]
#[command(about = "Generate Rust project templates", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate a new project from a template
    Generate {
        /// Project name (must follow Rust package naming rules)
        #[arg(long)]
        name: String,

        /// Template to use
        #[arg(long)]
        template: String,

        /// Destination path (default: ./<project-name>)
        #[arg(long)]
        path: Option<PathBuf>,
    },
    
    /// List available templates
    List,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let generator = Generator::new();

    match cli.command {
        Commands::Generate { name, template, path } => {
            let destination = path.unwrap_or_else(|| PathBuf::from(&name));
            
            let config = GeneratorConfig::new(name, template, destination);
            
            match generator.generate(&config) {
                Ok(project) => {
                    println!("✓ Project created successfully at: {}", project.path.display());
                    println!("\nNext steps:");
                    println!("  cd {}", project.path.display());
                    println!("  cargo check");
                    Ok(())
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                    std::process::exit(1);
                }
            }
        }
        
        Commands::List => {
            println!("Available templates:\n");
            for template in generator.list_templates() {
                println!("  {} - {}", template.id, template.name);
                println!("    {}", template.description);
                println!();
            }
            Ok(())
        }
    }
}
