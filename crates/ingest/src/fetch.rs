
use ethers_core::types::H256;
use rpc::client::RpcClient;
use std::path::{Path, PathBuf};
use crate::raw_trace_path;
use crate::error::IngestError;
use futures_util::StreamExt;

pub async fn fetch_raw_trace(
    rpc: &RpcClient,
    base_dir: &Path,
    tx: H256,
) -> Result<PathBuf, IngestError> {
    let path = raw_trace_path(base_dir, tx);

    if path.exists() {
        return Ok(path);
    }

    let mut stream = rpc::methods::debug_trace_transaction(rpc, tx).await?;

    let mut data = Vec::new();
    while let Some(chunk) = stream.next().await {
        let bytes = chunk?;
        data.extend_from_slice(&bytes);
    }

    storage::raw::write_atomic_json(&path, data.as_slice())?;

    Ok(path)
}

