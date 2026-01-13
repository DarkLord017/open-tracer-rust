use std::path::{Path, PathBuf};
use ethers_core::types::H256;

pub mod fetch;
pub mod error;

pub fn raw_trace_path(base_dir: &Path, tx: H256) -> PathBuf {
    base_dir.join(format!("0x{:x}.json", tx))
}