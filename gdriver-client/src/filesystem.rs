use fuser::{Errno, ReplyEntry, Request};
use tracing::{info, instrument};

#[derive(Debug, Clone)]
pub(crate) struct Filesystem {}

impl Filesystem {
    pub fn new() -> Self {
        Filesystem {}
    }
}

impl fuser::Filesystem for Filesystem {
    #[instrument(skip(self, _req, parent, name, reply))]
    fn lookup(
        &self,
        _req: &Request,
        parent: fuser::INodeNo,
        name: &std::ffi::OsStr,
        reply: ReplyEntry,
    ) {
        info!("lookup: parent={}, name={:?}", parent, name);
        reply.error(Errno::ENOENT);
    }
}
