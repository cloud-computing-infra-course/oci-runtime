use anyhow::{Context, anyhow, ensure};
use nix::unistd::{chdir, chroot, sethostname};
use oci_spec::runtime::{Spec, State};
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    process::Command,
};

use crate::{
    capabilities, devices, mounts, rlimits,
    runtime_state::{STATE_FILE, SYNC_FILE},
};

use super::Result;

pub fn init(runtime_dir: impl AsRef<Path>) -> Result<()> {
    let runtime_dir = runtime_dir.as_ref();

    let state_path = runtime_dir.join(STATE_FILE);
    let state = State::load(state_path).context("load state")?;
    let bundle_path = state.bundle();

    let spec_path = bundle_path.join("config.json");
    let spec = Spec::load(spec_path).context("load spec")?;
    let process_spec = spec
        .process()
        .as_ref()
        .ok_or(anyhow!("property 'process' not set"))?;

    let sync_path = runtime_dir.join(SYNC_FILE);
    let mut sync_file = File::open(&sync_path).context("open sync fifo")?;

    // Container setup happens in this internal init process, after create()
    // has produced a "created" state and start() has opened the FIFO.

    let mut buf = [0u8; 1];
    sync_file.read(&mut buf).context("read from sync")?;
    drop(sync_file);

    // After setup, execute the configured process. args[0] is the executable
    // path as seen inside the container rootfs.
    let args = process_spec
        .args()
        .as_ref()
        .ok_or(anyhow!("args expected"))?;
    ensure!(!args.is_empty(), "at least one arg expected");

    let mut command = Command::new(&args[0]);
    command.args(&args[1..]);

    let mut child = command.spawn().context("spawn child")?;
    let _ = child.wait().context("wait child")?;

    Ok(())
}

fn bundle_rootfs(spec: &Spec, bundle_path: &Path) -> Result<PathBuf> {
    let root = spec
        .root()
        .as_ref()
        .ok_or(anyhow!("property 'root' not set"))?;
    let root_path = root.path();

    let bundle_rootfs = if root_path.is_absolute() {
        root_path.to_path_buf()
    } else {
        bundle_path.join(root_path).canonicalize()?
    };

    Ok(bundle_rootfs)
}
