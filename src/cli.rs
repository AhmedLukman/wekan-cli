use std::ffi::OsString;

use clap::{CommandFactory, FromArgMatches, Parser};

use crate::{commands::RootCommand, output::OutputFormat};

/// Clap copies the command tree into `help` before it expands deferred
/// subcommands. Keep the public parser complete for shell completions.
pub type Cli = CliParser<false>;

pub(crate) fn parse_for_execution(args: &[OsString]) -> Result<Cli, clap::Error> {
    let mut matches = CliParser::<true>::command().try_get_matches_from(args)?;
    Cli::from_arg_matches_mut(&mut matches).map_err(|error| error.format(&mut Cli::command()))
}

#[derive(Debug, Parser)]
#[command(
    name = "wekan",
    version,
    about = "Agent-first, human-friendly command-line client for Wekan",
    arg_required_else_help = true,
    after_help = "Examples:\n  wekan profile add local http://localhost:3000 --use\n  wekan auth login --username alice\n  wekan --output json board list\n  wekan card get card-id --board board-id --list list-id"
)]
pub struct CliParser<const DEFER: bool> {
    /// Wekan server base URL. Initializes or verifies a profile; public system/preflight probes and local-only logout also accept a missing profile.
    /// Not accepted by profile-management commands.
    #[arg(long, global = true, help_heading = "Global options")]
    pub server: Option<String>,

    /// Named local server profile. Overrides environment and active selection.
    /// Not accepted by profile-management commands.
    #[arg(
        long = "profile",
        global = true, help_heading = "Global options",
        value_parser = crate::config::profiles::parse_profile_name
    )]
    pub profile_name: Option<String>,

    /// Output format.
    #[arg(long, global = true, help_heading = "Global options", value_enum, default_value_t = OutputFormat::Human)]
    pub output: OutputFormat,

    /// Permit plaintext HTTP for a non-loopback server.
    #[arg(long, global = true, help_heading = "Global options")]
    pub allow_insecure_http: bool,

    #[command(subcommand)]
    pub command: RootCommand<DEFER>,
}
