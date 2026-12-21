//! Interactive mode for CLI

use crate::error::Result;
use dialoguer::{theme::ColorfulTheme, Confirm, Input, Select};
use rust_project_init_core::{Generator, GeneratorConfig};
use std::path::PathBuf;

/// Interactive prompt for project generation
pub struct InteractivePrompt {
    generator: Generator,
}

impl InteractivePrompt {
    /// Create a new interactive prompt
    pub fn new(generator: Generator) -> Self {
        Self { generator }
    }

    /// Run interactive mode
    pub fn run(&self) -> Result<GeneratorConfig> {
        println!("🚀 rust-project-init - Interactive Mode\n");

        // Get project name
        let project_name: String = Input::with_theme(&ColorfulTheme::default())
            .with_prompt("Project name")
            .validate_with(|input: &String| {
                rust_project_init_core::validator::validate_project_name(input)
                    .map(|_| ())
                    .map_err(|e| e.to_string())
            })
            .interact_text()?;

        // List available templates
        let templates = self.generator.list_templates();
        let template_names: Vec<String> = templates
            .iter()
            .map(|t| format!("{} - {}", t.id, t.name))
            .collect();

        let selection = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("Select template")
            .items(&template_names)
            .default(0)
            .interact()?;

        let template_id = templates[selection].id.as_str().to_string();

        // Get destination path
        let default_path = PathBuf::from(&project_name);
        let path_str = Input::with_theme(&ColorfulTheme::default())
            .with_prompt("Destination path")
            .default(default_path.display().to_string())
            .interact_text()?;

        let destination = PathBuf::from(path_str);

        // Show summary
        println!("\n📋 Project Configuration:");
        println!("  Name:        {}", project_name);
        println!("  Template:    {}", template_id);
        println!("  Destination: {}", destination.display());
        println!();

        // Confirm
        let confirmed = Confirm::with_theme(&ColorfulTheme::default())
            .with_prompt("Generate project?")
            .default(true)
            .interact()?;

        if !confirmed {
            anyhow::bail!("Project generation cancelled by user");
        }

        Ok(GeneratorConfig::new(project_name, template_id, destination))
    }
}
