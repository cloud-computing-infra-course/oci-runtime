use anyhow::{Context, bail};
use nix::{
    mount::{MsFlags, mount},
    sys::stat::{Mode, SFlag, makedev, mknod},
};
use oci_spec::runtime::{LinuxDevice, LinuxDeviceType};

use std::{
    fs::File,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
};

use super::Result;

pub fn create_devices(bundle_rootfs: &PathBuf, devices: &Option<Vec<LinuxDevice>>) -> Result<()> {
    // The public task supports the default Linux device nodes expected by OCI
    // validation; arbitrary configured devices are intentionally out of scope.
    create_default_devices(bundle_rootfs).context("default devices")?;
    if let Some(devices) = devices
        && !devices.is_empty()
    {
        // You do not need to implement this.
        bail!("only default devices are supported");
    }
    Ok(())
}

fn create_default_devices(bundle_rootfs: impl AsRef<Path>) -> Result<()> {
    let bundle_rootfs = bundle_rootfs.as_ref();

    // There are two ways how runtimes may mount default devices.
    // First way is to use `mknod`. It is safer, but requires "sudo".
    // Second is to bind-mount host device. That is what we want here.
    // And do not forget about some default symlinks here.

    Ok(())
}

fn bind_mount_from_host(bundle_rootfs: &Path, device: &str) -> Result<()> {
    // Bind-mounting host devices is enough for this educational runtime and
    // avoids requiring mknod permissions in the validation container.
    // TODO: your code here.
    unimplemented!()
}
