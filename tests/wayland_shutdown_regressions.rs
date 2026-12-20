use zalo_rust::gui::native_vsync_enabled;

#[test]
fn native_vsync_disabled_only_on_linux_wayland() {
    assert!(!native_vsync_enabled(true, true));
    assert!(native_vsync_enabled(true, false));
    assert!(native_vsync_enabled(false, false));
    assert!(native_vsync_enabled(false, true));
}
