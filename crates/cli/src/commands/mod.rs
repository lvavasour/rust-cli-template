//! Command execution logic.

use crate::{cli, config::AppConfig};

/// Execute the parsed CLI command
pub fn execute(cli: cli::Cli, config: &AppConfig) {
    match cli.command {
        cli::Commands::Run { task, dry_run } => {
            run_task(&task, dry_run, config);
        }
        cli::Commands::Completions { shell } => {
            generate_completions(shell);
        }
    }
}

/// Run a task
fn run_task(task: &str, dry_run: bool, config: &AppConfig) {
    tracing::info!(task, dry_run, app_name = config.app.name, "Executing task");

    if dry_run {
        println!("DRY RUN: Would execute task '{task}'");
    } else {
        println!("Executing task '{task}'");
        // Add your task execution logic here
    }
}

/// Generate shell completions
fn generate_completions(shell: clap_complete::Shell) {
    use clap::CommandFactory;
    use clap_complete::generate;

    let mut cmd = cli::Cli::command();
    let bin_name = cmd.get_name().to_string();

    generate(shell, &mut cmd, bin_name, &mut std::io::stdout());
}
