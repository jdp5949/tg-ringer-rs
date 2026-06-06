#[test]
fn asset_name_has_prefix_and_arch() {
    let a = tg_ringer::asset_name();
    assert!(a.starts_with("tg-ringer-"), "got {a}");
    assert!(a.contains("amd64") || a.contains("arm64"), "got {a}");
}
