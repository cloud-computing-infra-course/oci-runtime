use anyhow::{Context, bail, ensure};
use nix::{sys::stat::Mode, unistd::mkfifo};
use oci_spec::runtime::{ContainerState, State, StateBuilder};
use serde::Serialize;
use std::{
    fs::{File, create_dir_all},
    io::Write,
    path::{Path, PathBuf},
};

use super::Result;

pub(crate) const STATE_FILE: &str = "state.json";
// FIFO used to keep create() and start() as separate OCI lifecycle steps.
pub(crate) const SYNC_FILE: &str = ".sync";

pub(crate) fn setup_runtime_dir(
    id: &str,
    runtime_path: impl AsRef<Path>,
    bundle_path: impl AsRef<Path>,
) -> Result<()> {
    let runtime_path = runtime_path.as_ref();

    // The runtime directory is the only persistent state for this minimal
    // runtime: state.json plus the synchronization FIFO.
    create_dir_all(runtime_path)?;

    let state_path = runtime_path.join(STATE_FILE);
    let state = StateBuilder::default()
        .id(id)
        .status(ContainerState::Creating)
        .bundle(bundle_path.as_ref())
        .build()
        .context("building state")?;

    save_to_json(state_path, state)?;

    let sync_path = runtime_path.join(SYNC_FILE);
    mkfifo(&sync_path, Mode::S_IRWXU).context("mkfifo")?;

    Ok(())
}

pub(crate) fn save_to_json(state_path: impl AsRef<Path>, state: impl Serialize) -> Result<()> {
    let mut file = File::create(&state_path)?;
    serde_json::to_writer_pretty(&mut file, &state)?;
    writeln!(&mut file)?;
    Ok(())
}

pub(crate) fn set_state_created(runtime_path: impl AsRef<Path>, pid: i32) -> Result<()> {
    let container_path = runtime_path.as_ref();
    let state_path = container_path.join(STATE_FILE);

    let mut state = load_state(runtime_path)?;
    ensure!(*state.status() == ContainerState::Creating);
    state.set_status(ContainerState::Created);
    state.set_pid(Some(pid));

    save_to_json(state_path, state)?;
    Ok(())
}

pub(crate) fn set_state_running(runtime_path: impl AsRef<Path>) -> Result<()> {
    let container_path = runtime_path.as_ref();
    let state_path = container_path.join(STATE_FILE);

    let mut state = load_state(runtime_path)?;
    if *state.status() == ContainerState::Created {
        state.set_status(ContainerState::Running);
        save_to_json(state_path, state)?;
    }

    Ok(())
}

pub(crate) fn load_state(runtime_dir: impl AsRef<Path>) -> Result<State> {
    let state_path = runtime_dir.as_ref().join(STATE_FILE);
    ensure!(state_path.exists(), "container does not exist");

    // Refresh created/running state by checking whether the recorded process
    // still exists and is not a zombie.
    let mut state = State::load(&state_path).context("load state")?;
    if matches!(
        state.status(),
        ContainerState::Created | ContainerState::Running
    ) {
        let &Some(pid) = state.pid() else {
            bail!("no pid for status {}", state.status())
        };
        if !pid_is_alive(pid) {
            state.set_status(ContainerState::Stopped);
        }
        save_to_json(state_path, &state)?;
    }

    Ok(state)
}

pub(crate) fn pid_is_alive(pid: i32) -> bool {
    let proc_path = PathBuf::from(format!("/proc/{pid}"));
    if !proc_path.exists() {
        return false;
    }

    let Ok(stat) = std::fs::read_to_string(proc_path.join("stat")) else {
        return true;
    };

    let Some(rest) = stat.rsplit_once(") ") else {
        return true;
    };

    !rest.1.starts_with("Z ")
}
