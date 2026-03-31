use webkit6::prelude::*;
use webkit6::{WebView, NetworkSession};

pub fn create_webview() -> WebView {
    // Define persistent paths for session management
    let data_dir = "/home/thecaptaan/Documents/swaraj/setu/.setu_data";
    let cache_dir = "/home/thecaptaan/Documents/swaraj/setu/.setu_cache";

    // 1. Create a persistent NetworkSession with the specified storage paths
    let session = NetworkSession::builder()
        .data_directory(data_dir)
        .cache_directory(cache_dir)
        .build();

    // 2. Initialize the WebView with the persistent NetworkSession
    let webview = WebView::builder()
        .network_session(&session)
        .build();

    // Load a default URL
    webview.load_uri("https://www.google.com");
    
    webview
}
