use bytes::Bytes;
use futures_util::Stream;
use ethers_core::types::H256;
use crate::client::RpcClient;

pub async fn debug_trace_transaction(
    rpc: &RpcClient,
    tx: H256,
) -> Result<impl Stream<Item = Result<Bytes, reqwest::Error>>, reqwest::Error> {
    let body = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "debug_traceTransaction",
        "params": [
            format!("0x{:x}", tx),
            { "timeout": "0s" }
        ]
    });

    println!("[debug_trace_transaction] Request body: {}", body);

    let resp = rpc
        .client()
        .post(rpc.url())
        .json(&body)
        .send()
        .await?
        .error_for_status()?;

    Ok(resp.bytes_stream())
}
