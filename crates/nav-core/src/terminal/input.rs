#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TerminalInput {
    bytes: Vec<u8>,
}

impl TerminalInput {
    pub fn new(bytes: impl Into<Vec<u8>>) -> Self {
        Self {
            bytes: bytes.into(),
        }
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn into_bytes(self) -> Vec<u8> {
        self.bytes
    }

    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    pub fn len(&self) -> usize {
        self.bytes.len()
    }
}

impl From<Vec<u8>> for TerminalInput {
    fn from(bytes: Vec<u8>) -> Self {
        Self::new(bytes)
    }
}
