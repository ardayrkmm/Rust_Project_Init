//! Template discovery and metadata

use crate::error::{Error, Result};
use std::fmt;

/// Template identifier
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TemplateId(String);

impl TemplateId {
    /// Create a new TemplateId
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }

    /// Get the template ID as a string slice
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for TemplateId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Template metadata
#[derive(Debug, Clone)]
pub struct Template {
    pub id: TemplateId,
    pub name: String,
    pub description: String,
}

impl Template {
    /// Create a new Template
    pub fn new(id: impl Into<String>, name: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            id: TemplateId::new(id),
            name: name.into(),
            description: description.into(),
        }
    }
}

/// Template registry for discovering available templates
pub struct TemplateRegistry {
    templates: Vec<Template>,
}

impl TemplateRegistry {
    /// Create a new template registry with built-in templates
    pub fn new() -> Self {
        let templates = vec![
            Template::new(
                "basic",
                "Basic Application",
                "A minimal Rust application with main.rs and Cargo.toml",
            ),
            Template::new(
                "cli",
                "CLI Application",
                "Command-line application with argument parsing and configuration",
            ),
            Template::new(
                "library",
                "Library",
                "Rust library crate with public API and documentation",
            ),
            Template::new(
                "rest-api",
                "REST API",
                "REST API server with Axum, routing, and health checks",
            ),
            Template::new(
                "workspace",
                "Cargo Workspace",
                "Multi-crate workspace with shared dependencies",
            ),
            Template::new(
                "clean-architecture",
                "Clean Architecture",
                "Layered architecture with domain, application, and infrastructure",
            ),
            Template::new(
                "modular-monolith",
                "Modular Monolith",
                "Monolithic application with domain-based module separation",
            ),
        ];

        Self { templates }
    }

    /// List all available templates
    pub fn list(&self) -> &[Template] {
        &self.templates
    }

    /// Find a template by ID
    pub fn find(&self, id: &str) -> Result<&Template> {
        self.templates
            .iter()
            .find(|t| t.id.as_str() == id)
            .ok_or_else(|| {
                let available = self
                    .templates
                    .iter()
                    .map(|t| t.id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                Error::TemplateNotFound(id.to_string(), available)
            })
    }
}

impl Default for TemplateRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_registry_basic_template_exists() {
        let registry = TemplateRegistry::new();
        let basic = registry.find("basic");
        assert!(basic.is_ok());
        assert_eq!(basic.unwrap().id.as_str(), "basic");
    }

    #[test]
    fn test_registry_unknown_template_error() {
        let registry = TemplateRegistry::new();
        let result = registry.find("unknown");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("not found"));
    }

    #[test]
    fn test_template_id_display() {
        let id = TemplateId::new("basic");
        assert_eq!(format!("{}", id), "basic");
    }
}
