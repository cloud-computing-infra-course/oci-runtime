use nix::sys::resource::{Resource, setrlimit};
use oci_spec::runtime::{PosixRlimit, PosixRlimitType};

use super::Result;

pub fn set(rlimits: &Vec<PosixRlimit>) -> Result<()> {
    // TODO: your code here.
    unimplemented!()
}

fn map_resource(typ: PosixRlimitType) -> Resource {
    use PosixRlimitType::*;
    use Resource::*;

    match typ {
        RlimitCpu => RLIMIT_CPU,
        RlimitFsize => RLIMIT_FSIZE,
        RlimitData => RLIMIT_DATA,
        RlimitStack => RLIMIT_STACK,
        RlimitCore => RLIMIT_CORE,
        RlimitRss => RLIMIT_RSS,
        RlimitNproc => RLIMIT_NPROC,
        RlimitNofile => RLIMIT_NOFILE,
        RlimitMemlock => RLIMIT_MEMLOCK,
        RlimitAs => RLIMIT_AS,
        RlimitLocks => RLIMIT_LOCKS,
        RlimitSigpending => RLIMIT_SIGPENDING,
        RlimitMsgqueue => RLIMIT_MSGQUEUE,
        RlimitNice => RLIMIT_NICE,
        RlimitRtprio => RLIMIT_RTPRIO,
        RlimitRttime => RLIMIT_RTTIME,
    }
}
