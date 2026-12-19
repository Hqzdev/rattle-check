mod analysis;
mod bench;
mod contracts;
mod doctor;
mod install;
mod mcp;
mod report;

use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};
use serde_json::Value;
use std::{path::PathBuf, process::ExitCode};

#[derive(Parser)]
#[command(version, about, propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: Command,
    /// Emit machine-readable results instead of the terminal report.
    #[arg(long, global = true)]
    json: bool,
}

#[derive(Subcommand)]
enum Command {
    /// Inventory functions and run explicitly declared finite checks.
    Scan(Scan),
    /// List functions worth reviewing without running checks.
    Scout(Scan),
    /// Find counterexamples in declared or explicitly selected functions.
    Hunt {
        #[command(flatten)]
        scan: Scan,
        /// Select a single two-argument function by name.
        #[arg(long, requires = "rule")]
        function: Option<String>,
        #[arg(long, requires = "function")]
        rule: Option<rattle_check::Rule>,
        /// Largest argument value to enumerate (0 to 255).
        #[arg(long, default_value_t = 32, value_parser = clap::value_parser!(u8))]
        bound: u8,
    },
    /// Check every declared rule. Exit 1 on a mismatch or incomplete check.
    Verify(Scan),
    /// Show evidence coverage by file.
    Map(Scan),
    /// Compare declared checks in two snapshots of a source file.
    Diff { before: PathBuf, after: PathBuf },
    /// Check local Rattle prerequisites without starting a build.
    Doctor { checkout: Option<PathBuf> },
    /// Run the upstream cat example in a trusted Rattle checkout.
    Playground {
        #[arg(long)]
        trusted_checkout: PathBuf,
    },
    /// Compare a compiled Rattle kernel against the Rust oracles.
    CrossCheck { binary: PathBuf },
    /// Time two trusted executables after checking their stdout.
    Benchmark {
        rust: PathBuf,
        rattle: PathBuf,
        input: PathBuf,
    },
    /// Enumerate Ada's stock contract and its repair.
    Cheese,
    /// Install project skills or remove unchanged packages.
    Install {
        #[arg(value_enum)]
        client: Client,
        project: PathBuf,
        skills: Vec<String>,
        #[arg(long)]
        remove: bool,
    },
    /// Serve read-only source analysis tools on standard input and output.
    Mcp,
}

#[derive(Clone, clap::Args)]
struct Scan {
    /// Rust or TypeScript file, or a directory to walk.
    #[arg(default_value = ".")]
    path: PathBuf,
}

#[derive(Clone, Copy, ValueEnum)]
enum Client {
    Codex,
    Claude,
    Both,
}

fn run(cli: Cli) -> Result<bool> {
    use Command::*;
    let mut failed = false;
    let value: Value = match cli.command {
        Scan(scan) => analysis::run(&scan.path, analysis::Mode::Scan)?,
        Scout(scan) => analysis::run(&scan.path, analysis::Mode::Scout)?,
        Map(scan) => analysis::run(&scan.path, analysis::Mode::Map)?,
        Hunt {
            scan,
            function,
            rule,
            bound,
        } => analysis::run(
            &scan.path,
            analysis::Mode::Hunt(function.zip(rule).map(|(name, rule)| (name, rule, bound))),
        )?,
        Verify(scan) => {
            let report = analysis::run(&scan.path, analysis::Mode::Verify)?;
            failed = report["ok"] != true;
            report
        }
        Diff { before, after } => analysis::diff(&before, &after)?,
        Doctor { checkout } => doctor::inspect(checkout.as_deref())?,
        Playground { trusted_checkout } => doctor::lab(&trusted_checkout)?,
        CrossCheck { binary } => contracts::cross_check(&binary)?,
        Benchmark {
            rust,
            rattle,
            input,
        } => bench::compare(&rust, &rattle, &input)?,
        Cheese => contracts::cheese(),
        Install {
            client,
            project,
            skills,
            remove,
        } => install::apply(client, &project, skills, remove)?,
        Mcp => {
            mcp::serve()?;
            return Ok(false);
        }
    };
    report::print(value, cli.json)?;
    Ok(failed)
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(true) => ExitCode::FAILURE,
        Ok(false) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::from(2)
        }
    }
}
