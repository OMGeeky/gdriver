use crate::INode;

pub enum BackendRequest {
    ReadDir(INode),
    Lookup(INode),
}
