use serde::{Deserialize, Serialize};
use std::fmt;
use std::fmt::{Display, Formatter};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct INode(pub u64);
impl INode {
    pub const ROOT: INode = INode(1);
}
impl From<INode> for u64 {
    fn from(fh: INode) -> Self {
        fh.0
    }
}

impl Display for INode {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.0, f)
    }
}
