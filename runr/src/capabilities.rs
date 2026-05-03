use anyhow::Context;
use caps::{CapSet, CapsHashSet};
use oci_spec::runtime::{Capabilities, Capability};

use super::Result;

use oci_spec::runtime::LinuxCapabilities;

pub fn set_capabilities(capabilities: &LinuxCapabilities) -> Result<()> {
    if let Some(bounding) = capabilities.bounding() {
        set_capabilities_for(CapSet::Bounding, bounding)?;
    }
    if let Some(effective) = capabilities.effective() {
        set_capabilities_for(CapSet::Effective, effective)?;
    }
    if let Some(inheritable) = capabilities.inheritable() {
        set_capabilities_for(CapSet::Inheritable, inheritable)?;
    }
    if let Some(permitted) = capabilities.permitted() {
        set_capabilities_for(CapSet::Permitted, permitted)?;
    }
    if let Some(ambient) = capabilities.ambient() {
        set_capabilities_for(CapSet::Ambient, ambient)?;
    }
    Ok(())
}

fn set_capabilities_for(set: CapSet, capabilities: &Capabilities) -> Result<()> {
    // OCI and caps use different enum types, so map the requested capability
    // names before applying them to a Linux capability set.
    let expected_caps = capabilities
        .iter()
        .map(map_capabilities)
        .collect::<CapsHashSet>();
    if matches!(set, CapSet::Bounding) {
        // The bounding set can only drop capabilities from the current thread.
        // TODO: your code here.
        unimplemented!()
    } else {
        // TODO: your code here.
        unimplemented!()
    }
    Ok(())
}

fn map_capabilities(c: &Capability) -> caps::Capability {
    use Capability::*;
    use caps::Capability::*;
    match c {
        AuditControl => CAP_AUDIT_CONTROL,
        AuditRead => CAP_AUDIT_READ,
        AuditWrite => CAP_AUDIT_WRITE,
        BlockSuspend => CAP_BLOCK_SUSPEND,
        Bpf => CAP_BPF,
        CheckpointRestore => CAP_CHECKPOINT_RESTORE,
        Chown => CAP_CHOWN,
        DacOverride => CAP_DAC_OVERRIDE,
        DacReadSearch => CAP_DAC_READ_SEARCH,
        Fowner => CAP_FOWNER,
        Fsetid => CAP_FSETID,
        IpcLock => CAP_IPC_LOCK,
        IpcOwner => CAP_IPC_OWNER,
        Kill => CAP_KILL,
        Lease => CAP_LEASE,
        LinuxImmutable => CAP_LINUX_IMMUTABLE,
        MacAdmin => CAP_MAC_ADMIN,
        MacOverride => CAP_MAC_OVERRIDE,
        Mknod => CAP_MKNOD,
        NetAdmin => CAP_NET_ADMIN,
        NetBindService => CAP_NET_BIND_SERVICE,
        NetBroadcast => CAP_NET_BROADCAST,
        NetRaw => CAP_NET_RAW,
        Perfmon => CAP_PERFMON,
        Setgid => CAP_SETGID,
        Setfcap => CAP_SETFCAP,
        Setpcap => CAP_SETPCAP,
        Setuid => CAP_SETUID,
        SysAdmin => CAP_SYS_ADMIN,
        SysBoot => CAP_SYS_BOOT,
        SysChroot => CAP_SYS_CHROOT,
        SysModule => CAP_SYS_MODULE,
        SysNice => CAP_SYS_NICE,
        SysPacct => CAP_SYS_PACCT,
        SysPtrace => CAP_SYS_PTRACE,
        SysRawio => CAP_SYS_RAWIO,
        SysResource => CAP_SYS_RESOURCE,
        SysTime => CAP_SYS_TIME,
        SysTtyConfig => CAP_SYS_TTY_CONFIG,
        Syslog => CAP_SYSLOG,
        WakeAlarm => CAP_WAKE_ALARM,
    }
}
