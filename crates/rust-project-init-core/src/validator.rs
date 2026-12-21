//! Project name and path validation

use crate::error::{Error, Result};
use std::path::Path;

/// Validate a project name according to Cargo package naming rules
///
/// Valid names:
/// - Must start with alphabetic character or underscore
/// - Can contain alphanumeric characters, underscores, and hyphens
/// - Should not be empty
pub fn validate_project_name(name: &str) -> Result<()> {
    if name.is_empty() {
        return Err(Error::InvalidProjectName(
            "Project name cannot be empty".to_string(),
        ));
    }

    // Check first character
    let first_char = name.chars().next().unwrap();
    if !first_char.is_alphabetic() && first_char != '_' {
        return Err(Error::InvalidProjectName(format!(
            "Project name '{}' must start with a letter or underscore",
            name
        )));
    }

    // Check all characters
    for ch in name.chars() {
        if !ch.is_alphanumeric() && ch != '_' && ch != '-' {
            return Err(Error::InvalidProjectName(format!(
                "Project name '{}' contains invalid character '{}'. Only alphanumeric, underscore, and hyphen are allowed",
                name, ch
            )));
        }
    }

    Ok(())
}

/// Check if a destination path is safe to write to
///
/// Returns Ok if:
/// - Path does not exist
/// - Path exists but is an empty directory
///
/// Returns Err if:
/// - Path exists and contains files
pub fn validate_destination(path: &Path) -> Result<()> {
    if !path.exists() {
        return Ok(());
    }

    // Check if directory is empty
    if path.is_dir() {
        let mut entries = std::fs::read_dir(path)
            .map_err(|e| Error::DirectoryCreationFailed(e))?;
        
        if entries.next().is_some() {
            return Err(Error::DestinationNotEmpty(path.to_path_buf()));
        }
    } else {
        // Path exists but is not a directory
        return Err(Error::DestinationNotEmpty(path.to_path_buf()));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_project_names() {
        assert!(validate_project_name("my_project").is_ok());
        assert!(validate_project_name("my-project").is_ok());
        assert!(validate_project_name("myproject").is_ok());
        assert!(validate_project_name("_private").is_ok());
        assert!(validate_project_name("MyProject").is_ok());
        assert!(validate_project_name("my_project_123").is_ok());
    }

    #[test]
    fn test_invalid_project_names() {
        assert!(validate_project_name("").is_err());
        assert!(validate_project_name("123project").is_err());
        assert!(validate_project_name("-project").is_err());
        assert!(validate_project_name("my project").is_err());
        assert!(validate_project_name("my.project").is_err());
        assert!(validate_project_name("my@project").is_err());
    }

    #[test]
    fn test_validate_nonexistent_destination() {
        let path = Path::new("/nonexistent/path/that/does/not/exist");
        assert!(validate_destination(path).is_ok());
    }
}
