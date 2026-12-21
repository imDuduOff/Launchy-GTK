use launchy_core::download::{DownloadClient, DownloadManifest};

const MANIFEST: &str = r#"{"id":"alpha","title":"Alpha","version":"1.0.0","url":"https://cdn.example.invalid/alpha.zip","sha256":"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef","size_bytes":42}"#;

#[test]
fn manifest_is_parsed_and_validated() {
    let manifest = DownloadManifest::parse(MANIFEST).unwrap();
    assert_eq!(manifest.id, "alpha");
    assert_eq!(manifest.size_bytes, 42);
}

#[test]
fn manifest_url_is_constructed_safely() {
    let client = DownloadClient::new("https://games.launchy.vynora.fr/game/");
    assert_eq!(
        client.manifest_url("alpha-1").unwrap(),
        "https://games.launchy.vynora.fr/game/alpha-1"
    );
    assert!(client.manifest_url("../secret").is_err());
}

#[test]
fn insecure_package_url_is_rejected() {
    let source = MANIFEST.replace("https://", "http://");
    assert!(DownloadManifest::parse(&source).is_err());
}
