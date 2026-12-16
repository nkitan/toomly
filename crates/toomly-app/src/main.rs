//! `toomly` binary entrypoint: GUI mode, CLI module control, diagnostics, and AI Forge.

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use toomly_modules::ai_forge::{scaffold_feature, FeatureSpec};
use toomly_modules::ModuleRegistry;
use tracing_subscriber::EnvFilter;

fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        let registry = ModuleRegistry::with_builtins();
        let code = toomly_ui::run_app(registry);
        return if code == 0 {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        };
    }

    match run_cli(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run_cli(args: &[String]) -> anyhow::Result<()> {
    let mut registry = ModuleRegistry::with_builtins();

    match args[0].as_str() {
        "list" => {
            for (manifest, enabled) in registry.list() {
                let state = if enabled { "enabled" } else { "disabled" };
                println!("{:<20} [{:<8}] {}", manifest.id, state, manifest.summary);
            }
        }
        "doctor" => {
            let p = registry.platform();
            println!("distro:  {}", p.distro.id());
            println!("desktop: {}", p.desktop.id());
            println!("session: {:?}", p.session);
        }
        "enable" => {
            let id = args
                .get(1)
                .ok_or_else(|| anyhow::anyhow!("missing module id"))?;
            registry.enable(id)?;
            println!("enabled {id}");
        }
        "disable" => {
            let id = args
                .get(1)
                .ok_or_else(|| anyhow::anyhow!("missing module id"))?;
            registry.disable(id)?;
            println!("disabled {id}");
        }
        "run" => {
            let id = args
                .get(1)
                .ok_or_else(|| anyhow::anyhow!("missing module id"))?;
            let cmd = args
                .get(2)
                .ok_or_else(|| anyhow::anyhow!("missing command"))?;
            let extra = args.get(3..).unwrap_or(&[]);
            let out = registry.dispatch_command(id, cmd, extra)?;
            println!("{}", out.message);
        }
        "forge" => {
            let spec_path = args
                .get(1)
                .ok_or_else(|| anyhow::anyhow!("usage: toomly forge <feature-spec.json>"))?;
            let raw = fs::read_to_string(spec_path)?;
            let spec: FeatureSpec = serde_json::from_str(&raw)?;
            let root = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
            let created = scaffold_feature(&root, &spec)?;
            for path in created {
                println!("created {}", path.display());
            }
        }
        "--help" | "-h" | "help" => {
            print_help();
        }
        other => {
            anyhow::bail!("unknown subcommand '{other}' (run `toomly --help`)");
        }
    }
    Ok(())
}

fn print_help() {
    println!(
        "toomly — modular Linux utility suite & notch bubble

USAGE:
  toomly                         Launch the Notch Bubble & Control Center UI
  toomly list                    List all modules and enabled state
  toomly doctor                  Show detected Linux distro, desktop, and session
  toomly enable <id>             Enable a module
  toomly disable <id>            Disable a module
  toomly run <id> <cmd> [args]   Execute a module command
  toomly forge <spec.json>       Scaffold a new AI-generated module"
    );
}
