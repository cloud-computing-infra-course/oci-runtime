use anyhow::Context;
use nix::sched::{CloneFlags, unshare};
use oci_spec::runtime::{Linux, LinuxIdMapping, LinuxNamespace, LinuxNamespaceType};
use std::{fmt::Write as _, fs::write, io::ErrorKind};

use super::Result;

pub(crate) fn setup_namespaces(linux: &Linux) -> Result<()> {
    if let Some(namespaces) = linux.namespaces() {
        unshare_namespaces(namespaces)?;
    }
    if let Some(uid_mapping) = linux.uid_mappings() {
        apply_uid_mappings(uid_mapping)?;
    }
    if let Some(gid_mapping) = linux.uid_mappings() {
        apply_gid_mappings(gid_mapping)?;
    }
    Ok(())
}

fn apply_uid_mappings(mapping: &[LinuxIdMapping]) -> Result<()> {
    // TODO: your code here.
    unimplemented!()
}

fn apply_gid_mappings(mapping: &[LinuxIdMapping]) -> Result<()> {
    // TODO: your code here.
    unimplemented!()
}

pub(crate) fn unshare_namespaces(namespaces: &Vec<LinuxNamespace>) -> Result<()> {
    // TODO: your code here.
    unimplemented!()
}

pub(crate) fn namespace_flag(typ: LinuxNamespaceType) -> CloneFlags {
    match typ {
        LinuxNamespaceType::Mount => CloneFlags::CLONE_NEWNS,
        LinuxNamespaceType::Cgroup => CloneFlags::CLONE_NEWCGROUP,
        LinuxNamespaceType::Uts => CloneFlags::CLONE_NEWUTS,
        LinuxNamespaceType::Ipc => CloneFlags::CLONE_NEWIPC,
        LinuxNamespaceType::User => CloneFlags::CLONE_NEWUSER,
        LinuxNamespaceType::Pid => CloneFlags::CLONE_NEWPID,
        LinuxNamespaceType::Network => CloneFlags::CLONE_NEWNET,
        LinuxNamespaceType::Time => CloneFlags::empty(),
    }
}
