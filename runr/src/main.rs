use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use nix::{sys::signal::Signal, unistd::getuid};
use serde_json::to_writer_pretty;

use std::{
    convert::TryFrom, env::current_dir, fs::OpenOptions, io::stdout, path::PathBuf, str::FromStr,
};

type ContainerId = String;

// The OCI CLI stores per-container runtime state outside the OCI bundle.
// Keeping it under the current user's /run/user directory avoids sharing state
// between users on the same machine.
fn runtime_path(uid: u32, id: &str) -> PathBuf {
    PathBuf::from(format!("/run/user/{}/runr/containers/{}", uid, id))
}

// OCI tools commonly pass signals as "KILL", "SIGKILL", or "9"; accept all
// three forms and normalize them to nix's Signal type.
fn parse_signal(raw: &str) -> std::result::Result<Signal, String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Err("signal cannot be empty".to_string());
    }

    if let Ok(value) = raw.parse::<i32>() {
        return Signal::try_from(value).map_err(|_| format!("unsupported signal number {value}"));
    }

    let upper = raw.to_ascii_uppercase();
    if let Ok(signal) = Signal::from_str(&upper) {
        return Ok(signal);
    }

    let prefixed = if upper.starts_with("SIG") {
        upper
    } else {
        format!("SIG{upper}")
    };

    Signal::from_str(&prefixed).map_err(|_| {
        format!("unsupported signal {raw}; expected signal name like KILL/SIGKILL or number like 9")
    })
}

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    Create {
        id: ContainerId,
        #[arg(long)]
        bundle: Option<PathBuf>,
        // OCI runtimes expose this option as --pid-file.
        #[arg(long = "pid-file")]
        pid_file: Option<PathBuf>,
    },
    Start {
        id: ContainerId,
    },
    Run {
        id: ContainerId,
        #[arg(long)]
        bundle: Option<PathBuf>,
        #[arg(long = "pid-file")]
        pid_file: Option<PathBuf>,
    },
    State {
        id: ContainerId,
    },
    Kill {
        id: ContainerId,
        #[arg(default_value = "SIGTERM", value_parser = parse_signal)]
        signal: Signal,
    },
    Delete {
        id: ContainerId,
        #[arg(long)]
        force: bool,
    },

    // Internal command used as the container init process. It is hidden from
    // normal CLI help because OCI users should not call it directly.
    #[clap(hide = true)]
    Init {
        runtime_dir: PathBuf,
    },
}

fn main() -> Result<()> {
    let log_file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("/runr.log")?;

    // Validation tests collect this file on failure, so runtime internals can
    // log freely without corrupting the OCI command stdout contract.
    env_logger::Builder::from_env(env_logger::Env::default().filter_or("RUNR_LOG", "info"))
        .target(env_logger::Target::Pipe(Box::new(log_file)))
        .init();

    let cli = Cli::parse();
    log::debug!("runr called with {:?}", cli.command);
    exec(cli).inspect_err(|err| log::error!("{err:?}"))?;
    Ok(())
}

fn exec(cli: Cli) -> Result<()> {
    match cli.command {
        Commands::State { id } => {
            let uid = getuid().as_raw();
            let runtime_dir = runtime_path(uid, &id);
            let state = runr::state(runtime_dir)?;
            log::debug!("status: {}", state.status());
            to_writer_pretty(stdout(), &state)?;
            println!()
        }
        Commands::Create {
            id,
            bundle,
            pid_file,
        } => {
            let uid = getuid().as_raw();
            let runtime_path = runtime_path(uid, &id);
            let bundle = match bundle {
                Some(bundle) => bundle,
                None => current_dir()?,
            };
            runr::create(&id, runtime_path, bundle, pid_file, false).context("create")?;
        }
        Commands::Start { id } => {
            let uid = getuid().as_raw();
            let runtime_dir = runtime_path(uid, &id);
            runr::start(runtime_dir).context("start")?;
        }
        Commands::Run {
            id,
            bundle,
            pid_file,
        } => {
            let uid = getuid().as_raw();
            let runtime_path = runtime_path(uid, &id);
            let bundle = match bundle {
                Some(bundle) => bundle,
                None => current_dir()?,
            };
            runr::create(&id, runtime_path, bundle, pid_file, true).context("run")?;
        }
        Commands::Kill { id, signal } => {
            let uid = getuid().as_raw();
            let runtime_dir = runtime_path(uid, &id);
            runr::kill(runtime_dir, signal).context("kill")?;
        }
        Commands::Delete { id, force } => {
            let uid = getuid().as_raw();
            let runtime_dir = runtime_path(uid, &id);
            runr::delete(runtime_dir, force).context("delete")?;
        }
        Commands::Init { runtime_dir } => runr::init(runtime_dir).context("init")?,
    }
    Ok(())
}
