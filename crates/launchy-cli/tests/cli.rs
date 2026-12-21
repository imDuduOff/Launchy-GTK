use launchy_core::service::{CatalogEntry, CatalogService};

#[test]
fn catalog_builds_the_download_request() {
    let entry = CatalogEntry {
        id: "example".into(),
        title: "Example".into(),
        description: "Example game".into(),
        file_name: "example.zip".into(),
    };
    let service = CatalogService::default();
    let request = service.download_request(&entry, "/tmp/games").unwrap();
    assert_eq!(request.remote_id, "example");
    assert_eq!(request.file_name, "example.zip");
    assert_eq!(request.destination_dir, "/tmp/games");
}
