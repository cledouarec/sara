//! Init command implementation: writes a starter configuration file.

use std::error::Error;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use clap::Args;
use sara_core::config::OutputConfig;

use crate::output::{print_error, print_success};

/// Arguments for the init command.
#[derive(Args, Debug)]
pub struct InitArgs {
    /// Overwrite an existing configuration file
    #[arg(long)]
    pub force: bool,
}

/// Exit code for a configuration file that already exists.
const EXIT_CONFIG_EXISTS: u8 = 2;

/// Starter configuration written by `sara init`.
///
/// Every setting holds its default value, so the file behaves exactly like
/// having no configuration until it is edited.
const STARTER_CONFIG: &str = r#"# Sara configuration file.
# Reference: https://github.com/cledouarec/sara#configuration

# Optional: YAML file defining a custom domain model.
# Export the built-in model with `sara schema -o model.yaml` to start one.
# model_schema = "model.yaml"

[repositories]
# Directories scanned for Markdown documents, relative to the working directory.
paths = ["."]

[validation]
# Treat non-critical issues (orphan items, ...) as errors.
strict_mode = false
# Additional frontmatter fields accepted on items.
allowed_custom_fields = []

[output]
colors = true
emojis = true

[templates]
# Directories or .tera files overriding the built-in document bodies.
paths = []
"#;

/// Runs the init command, writing the starter configuration to `path`.
pub fn run(
    args: &InitArgs,
    path: &Path,
    output: &OutputConfig,
) -> Result<ExitCode, Box<dyn Error>> {
    match write_config(path, args.force) {
        Ok(()) => {
            print_success(
                output,
                &format!("Created configuration file {}", path.display()),
            );
            Ok(ExitCode::SUCCESS)
        }
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            print_error(
                output,
                &format!(
                    "Configuration file {} already exists. Use --force to overwrite.",
                    path.display()
                ),
            );
            Ok(ExitCode::from(EXIT_CONFIG_EXISTS))
        }
        Err(e) => {
            print_error(
                output,
                &format!("Failed to write {}: {}", path.display(), e),
            );
            Ok(ExitCode::FAILURE)
        }
    }
}

/// Writes the starter configuration, refusing to replace an existing file
/// unless `force` is set.
///
/// Without `force` the file is created exclusively, so a file appearing
/// between a check and the write is never clobbered.
fn write_config(path: &Path, force: bool) -> io::Result<()> {
    if force {
        return fs::write(path, STARTER_CONFIG);
    }
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(STARTER_CONFIG.as_bytes())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use sara_core::config::{Config, load_config};
    use tempfile::TempDir;

    use super::*;

    #[test]
    fn test_starter_config_holds_the_defaults() {
        let temp_dir = TempDir::new().unwrap();
        let path = temp_dir.path().join("sara.toml");
        write_config(&path, false).unwrap();

        let parsed = load_config(&path).unwrap();
        let defaults = Config::default();

        assert_eq!(parsed.repositories.paths, vec![PathBuf::from(".")]);
        assert_eq!(parsed.model_schema, defaults.model_schema);
        assert_eq!(
            parsed.validation.strict_mode,
            defaults.validation.strict_mode
        );
        assert_eq!(
            parsed.validation.allowed_custom_fields,
            defaults.validation.allowed_custom_fields
        );
        assert_eq!(parsed.output.colors, defaults.output.colors);
        assert_eq!(parsed.output.emojis, defaults.output.emojis);
        assert_eq!(parsed.templates.paths, defaults.templates.paths);
    }
}
