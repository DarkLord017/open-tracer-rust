use std::env;
use ethers_core::types::H256;
use ingest::fetch::fetch_raw_trace;
use ingest::raw_trace_path;
use rpc::client::RpcClient;
use tempfile::tempdir;

/// Test that raw_trace_path generates correct path format
#[test]
fn test_raw_trace_path_format() {
    let base = std::path::Path::new("/data/traces");
    let tx: H256 = "0x66f38845b894656b03a9321e2baf6fa7c21a5c4b2a608e8a7ff23d1345a0c8d7"
        .parse()
        .unwrap();
    
    let path = raw_trace_path(base, tx);
    
    assert!(path.to_string_lossy().starts_with("/data/traces/0x"));
    assert!(path.to_string_lossy().ends_with(".json"));
}

/// Test that fetch_raw_trace returns cached path if file exists
#[tokio::test]
async fn test_fetch_raw_trace_returns_cached() {
    let dir = tempdir().unwrap();
    let tx: H256 = "0x66f38845b894656b03a9321e2baf6fa7c21a5c4b2a608e8a7ff23d1345a0c8d7"
        .parse()
        .unwrap();
    
    // Create a dummy cached file
    let path = raw_trace_path(dir.path(), tx);
    std::fs::write(&path, r#"{"cached": true}"#).unwrap();
    
    // Even with invalid RPC URL, should return cached path
    let client = RpcClient::new("http://invalid-url".to_string());
    let result = fetch_raw_trace(&client, dir.path(), tx).await;
    
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), path);
}

/// Integration test: fetch real trace from RPC (requires RPC_URL and TEST_TX env vars)
#[tokio::test]
#[ignore] // Run with: cargo test -p ingest --test fetch_test -- --ignored --nocapture
async fn test_fetch_raw_trace_from_rpc() {
    dotenvy::dotenv().ok();
    
    let rpc_url = env::var("RPC_URL").expect("RPC_URL must be set");
    let tx_hash = env::var("TEST_TX").expect("TEST_TX must be set");
    
    let client = RpcClient::new(rpc_url);
    let tx: H256 = tx_hash.parse().expect("Invalid TX hash");
    
    let dir = std::path::Path::new("data/raw_traces");
    std::fs::create_dir_all(dir).expect("Failed to create data/raw_traces directory");
    let result = fetch_raw_trace(&client, dir, tx).await;
    
    match result {
        Ok(path) => {
            println!("Trace saved to: {:?}", path);
            assert!(path.exists(), "Output file should exist");
            
            let contents = std::fs::read_to_string(&path).unwrap();
            assert!(!contents.is_empty(), "File should not be empty");
            println!("File size: {} bytes", contents.len());
        }
        Err(e) => {
            panic!("fetch_raw_trace failed: {:?}", e);
        }
    }
}
