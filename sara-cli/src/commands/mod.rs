//! CLI command implementations.

mod check;
mod diff;
mod edit;
mod init;
mod interactive;
#[cfg(feature = "mcp")]
mod mcp;
mod new;
mod query;
mod report;
mod schema;

use std::env;
use std::error::Error;
use std::io;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Subcommand;
use sara_core::config::Config;
use sara_core::graph::KnowledgeGraph;
use sara_core::model::Item;
use sara_core::repository::{GitReader, GitRef, ScanWarning, parse_repositories};
use sara_core::service::load_graph;

use self::check::CheckArgs;
use self::diff::DiffArgs;
use self::edit::EditArgs;
use self::init::InitArgs;
use self::new::NewArgs;
use self::query::QueryArgs;
use self::report::ReportArgs;
use self::schema::SchemaArgs;
use crate::Cli;
use crate::output::print_warning;

/// Exit code reported when the user cancels an interactive prompt (128 + SIGINT).
const EXIT_CANCELLED: u8 = 130;

/// Returns the resolved repository paths, falling back to the current directory.
fn resolve_repositories(config: &Config) -> Result<Vec<PathBuf>, io::Error> {
    if config.repositories.paths.is_empty() {
        Ok(vec![env::current_dir()?])
    } else {
        Ok(config.repositories.paths.clone())
    }
}

/// Parses items from the configured repositories, returning the warnings
/// for skipped paths alongside the items.
fn parse_items(config: &Config) -> Result<(Vec<Item>, Vec<ScanWarning>), Box<dyn Error>> {
    let repos = resolve_repositories(config)?;
    let scan = parse_repositories(&repos);
    Ok((scan.items, scan.warnings))
}

/// Builds the knowledge graph from the items of the configured repositories,
/// printing a warning for every path skipped during the scan.
fn build_graph(config: &Config) -> Result<KnowledgeGraph, Box<dyn Error>> {
    let repos = resolve_repositories(config)?;
    let (graph, warnings) = load_graph(&repos)?;
    for warning in &warnings {
        print_warning(&config.output, &warning.to_string());
    }
    Ok(graph)
}

/// Parses items from the configured repositories at a specific Git reference.
///
/// Each path is resolved to its enclosing Git repository and the scan is
/// scoped to that path, so files outside the configured repositories are
/// never parsed.
fn parse_items_at(config: &Config, git_ref: &str) -> Result<Vec<Item>, Box<dyn Error>> {
    let repos = resolve_repositories(config)?;
    let git_ref = GitRef::parse(git_ref);
    let mut all_items = Vec::new();

    for repo_path in &repos {
        if !repo_path.exists() {
            tracing::warn!("Repository path does not exist: {}", repo_path.display());
            continue;
        }

        let reader = GitReader::discover(repo_path)?;
        let scope = reader.scope_from_path(repo_path)?;
        let items = reader.parse_commit(&git_ref, &scope)?;
        all_items.extend(items);
    }

    Ok(all_items)
}

/// Available CLI commands.
#[derive(Subcommand, Debug)]
#[command(disable_help_subcommand = true)]
pub enum Commands {
    /// Parse documents, build knowledge graph, and validate integrity
    Check(CheckArgs),

    /// Compare graphs between Git references
    Diff(DiffArgs),

    /// Edit existing document metadata by item ID (interactive mode if no flags provided)
    ///
    /// When modification flags are omitted, enters interactive mode which guides you through
    /// editing with current values shown as defaults. Interactive mode requires a TTY terminal.
    ///
    /// Examples:
    ///   sara edit SREQ-001                    # Interactive mode
    ///   sara edit SREQ-001 --name "New Name"  # Non-interactive mode
    Edit(EditArgs),

    /// Create a starter configuration file
    ///
    /// Writes the configuration file (`sara.toml`, or the path given with
    /// `-c`/`--config` or `SARA_CONFIG`) with every setting at its default
    /// value. An existing file is kept unless `--force` is given.
    ///
    /// Examples:
    ///   sara init                      # Create sara.toml
    ///   sara init -c docs/sara.toml    # Create it elsewhere
    Init(InitArgs),

    /// Serve the knowledge graph to AI agents over the Model Context Protocol
    ///
    /// Runs an MCP server on standard input and output: AI coding agents
    /// (Claude Code, Codex CLI, Gemini CLI, Cursor...) start it and query the
    /// graph through its tools instead of reading the Markdown files.
    ///
    /// Example agent configuration:
    ///   claude mcp add sara -- sara mcp
    #[cfg(feature = "mcp")]
    Mcp,

    /// Create a traceability item in a Markdown file
    ///
    /// When no subcommand is provided, enters interactive mode which guides you through
    /// creating a new traceability item with prompts for type, name, ID, and
    /// upstream references. Interactive mode requires a TTY terminal.
    ///
    /// Use a subcommand for non-interactive mode with type-specific options:
    ///   sara new adr, solution, use-case, scenario, system-requirement, etc.
    ///
    /// Examples:
    ///   sara new                                  # Interactive mode
    ///   sara new adr doc.md --status proposed     # Create ADR
    ///   sara new sysreq doc.md --specification "" # Create system requirement
    New(NewArgs),

    /// Query items and traceability chains
    Query(QueryArgs),

    /// Generate coverage and traceability reports
    Report(ReportArgs),

    /// Export the active model schema as YAML
    ///
    /// Prints the schema in use (the configured model_schema file, or the
    /// built-in default model when none is configured). Use it as the
    /// starting point for a custom model:
    ///   sara schema -o model.yaml
    Schema(SchemaArgs),
}

/// Returns repositories: CLI args take precedence, then config file, then current directory.
fn get_repositories(cli: &Cli, file_config: Option<&Config>) -> Result<Vec<PathBuf>, io::Error> {
    if !cli.repository.is_empty() {
        Ok(cli.repository.clone())
    } else if let Some(config) = file_config {
        if !config.repositories.paths.is_empty() {
            Ok(config.repositories.paths.clone())
        } else {
            Ok(vec![env::current_dir()?])
        }
    } else {
        Ok(vec![env::current_dir()?])
    }
}

/// Builds a merged [`Config`] from the file configuration and CLI overrides.
fn build_config(cli: &Cli, file_config: Option<&Config>) -> Result<Config, io::Error> {
    let mut config = file_config.cloned().unwrap_or_default();
    config.repositories.paths = get_repositories(cli, file_config)?;
    config.output = cli.output_config(file_config);
    Ok(config)
}

/// Runs the appropriate command.
pub fn run(cli: &Cli, file_config: Option<&Config>) -> Result<ExitCode, Box<dyn Error>> {
    let config = build_config(cli, file_config)?;

    match &cli.command {
        Commands::Check(args) => check::run(args, &config),
        Commands::Diff(args) => diff::run(args, &config),
        Commands::Edit(args) => edit::run(args, &config),
        Commands::Init(args) => init::run(args, &cli.config_path(), &config.output),
        #[cfg(feature = "mcp")]
        Commands::Mcp => mcp::run(&config),
        Commands::New(args) => new::run(args, &config),
        Commands::Query(args) => query::run(args, &config),
        Commands::Report(args) => report::run(args, &config),
        Commands::Schema(args) => schema::run(args, &config),
    }
}
