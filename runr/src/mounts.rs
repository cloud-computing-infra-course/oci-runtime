use anyhow::Context;
use nix::mount::{MsFlags, mount};
use oci_spec::runtime::Mount;
use std::{
    fs::create_dir_all,
    path::{Path, PathBuf},
};

use super::Result;

pub(crate) fn setup_mounts(bundle_rootfs: &Path, mounts: Option<&Vec<Mount>>) -> Result<()> {
    // OCI mount destinations are container paths. Each one must be resolved
    // under the bundle rootfs before calling mount(2).
    for mount_spec in mounts.iter().flat_map(|mounts| mounts.iter()) {
        setup_mount(bundle_rootfs, mount_spec)?;
    }
    Ok(())
}

fn setup_mount(bundle_rootfs: &Path, mount_spec: &Mount) -> Result<()> {
    let mut fstype = mount_spec.typ().as_deref();
    if fstype == Some("none") {
        fstype = None
    }

    // TODO: your code here.
    unimplemented!()
}

pub(crate) struct MountOptions {
    pub(crate) flags: MsFlags,
    pub(crate) data: Option<String>,
}

pub(crate) fn parse_mount_options(options: Option<&Vec<String>>) -> MountOptions {
    // Some OCI mount options are kernel flags; unknown options are passed as
    // comma-separated filesystem data.
    let mut flags = MsFlags::empty();
    let mut data = vec![];
    for opt in options.iter().flat_map(|options| options.iter()) {
        match opt.as_str() {
            "ro" => flags |= MsFlags::MS_RDONLY,
            "nosuid" => flags |= MsFlags::MS_NOSUID,
            "nodev" => flags |= MsFlags::MS_NODEV,
            "noexec" => flags |= MsFlags::MS_NOEXEC,
            "relatime" => flags |= MsFlags::MS_RELATIME,
            "strictatime" => flags |= MsFlags::MS_STRICTATIME,
            "rbind" => flags |= MsFlags::MS_BIND | MsFlags::MS_REC,
            _ => data.push(opt.as_str()),
        }
    }
    let data = if data.is_empty() {
        None
    } else {
        Some(data.join(","))
    };

    MountOptions { flags, data }
}

fn mount_target(bundle_rootfs: &Path, destination: &Path) -> Result<PathBuf> {
    // Convert an absolute in-container path like /proc into a host path inside
    // the unpacked rootfs.
    let mut dest = destination.to_path_buf();
    if dest.is_relative() {
        dest = Path::new("/").join(dest).canonicalize()?;
    }
    Ok(bundle_rootfs.join(dest.strip_prefix("/").unwrap()))
}
