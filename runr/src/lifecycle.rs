use anyhow::{Context, anyhow, ensure};
use nix::{
    sys::signal::{Signal, kill as nix_kill},
    unistd::Pid,
};
use oci_spec::runtime::{ContainerState, Spec, State};
use std::{
    fs::{File, remove_dir_all, write},
    io::Write,
    path::Path,
    process::Command,
};

use crate::{
    namespaces,
    runtime_state::{
        SYNC_FILE, load_state, set_state_created, set_state_running, setup_runtime_dir,
    },
};

use super::Result;

pub fn create(
    id: &str,
    runtime_path: impl AsRef<Path>,
    bundle_path: impl AsRef<Path>,
    pid_path: Option<impl AsRef<Path>>,
    run: bool,
) -> Result<()> {
    let runtime_path = runtime_path.as_ref();
    let bundle_path = bundle_path.as_ref();

    let spec_path = bundle_path.join("config.json");
    let spec = Spec::load(spec_path).context("load spec")?;

    setup_runtime_dir(id, runtime_path, bundle_path)?;

    // Namespace setup changes the current process context. The subsequently
    // spawned /proc/self/exe init process inherits that context.
    if let Some(linux) = spec.linux() {
        namespaces::setup_namespaces(linux)?;
    }

    // The init process performs container setup and then waits for start() to
    // release it through the synchronization FIFO.
    let mut child = Command::new("/proc/self/exe")
        .arg("init")
        .arg(runtime_path)
        .spawn()
        .context("spawn init")?;

    if let Some(pid_path) = pid_path {
        write(pid_path, child.id().to_string()).context("write pid to pid_path")?;
    }

    set_state_created(runtime_path, child.id() as i32)?;

    if run {
        start(runtime_path)?;
        child.wait()?;
    }

    Ok(())
}

pub fn start(runtime_dir: impl AsRef<Path>) -> Result<()> {
    let runtime_dir = runtime_dir.as_ref();

    let state = state(runtime_dir)?;

    let spec_path = state.bundle().join("config.json");
    let spec = Spec::load(spec_path)?;
    ensure!(
        spec.process().is_some(),
        "field `process` is not set in container spec"
    );

    // start() is the lifecycle edge from "created" to "running": it validates
    // state and writes to the FIFO that lets init continue.
    // TODO: your code here.
    unimplemented!()
}

pub fn kill(runtime_dir: impl AsRef<Path>, signal: Signal) -> Result<()> {
    let state = state(runtime_dir)?;

    // OCI kill sends a signal to an existing created/running container process.
    // TODO: your code here.
    unimplemented!()
}

pub fn delete(runtime_dir: impl AsRef<Path>, force: bool) -> Result<()> {
    let runtime_dir = runtime_dir.as_ref();
    let state = state(runtime_dir)?;
    // Runtime state is ordinary filesystem state. Deleting a live container is
    // allowed only for forceful cleanup.
    // TODO: your code here.
    unimplemented!()
}

pub fn state(runtime_dir: impl AsRef<Path>) -> Result<State> {
    load_state(runtime_dir)
}
