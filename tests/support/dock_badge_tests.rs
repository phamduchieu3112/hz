use super::{format_dock_badge_label, render_taskbar_badge_bgra, TASKBAR_BADGE_SIZE};

#[test]
fn dock_badge_label_formatting() {
    assert_eq!(format_dock_badge_label(0), None);
    assert_eq!(format_dock_badge_label(1), Some("1".to_string()));
    assert_eq!(format_dock_badge_label(42), Some("42".to_string()));
    assert_eq!(format_dock_badge_label(99), Some("99".to_string()));
    assert_eq!(format_dock_badge_label(100), Some("99+".to_string()));
    assert_eq!(format_dock_badge_label(999), Some("99+".to_string()));
}

#[test]
fn taskbar_badge_bgra_renders_circle_and_digits() {
    assert!(render_taskbar_badge_bgra(0).is_none());
    for count in [1usize, 9, 42, 99, 150] {
        let bgra = render_taskbar_badge_bgra(count).expect("non-zero unread renders badge");
        assert_eq!(bgra.len(), TASKBAR_BADGE_SIZE * TASKBAR_BADGE_SIZE * 4);
        assert_eq!(bgra[3], 0, "top-left corner must stay transparent");
        let white_pixels = bgra
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|px| px[0] == 255 && px[1] == 255 && px[2] == 255 && px[3] == 255)
            .count();
        let red_pixels = bgra
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|px| px[2] > 180 && px[1] < 100 && px[3] > 200)
            .count();
        assert!(
            white_pixels > 10,
            "count {count} must draw white glyph pixels"
        );
        assert!(
            red_pixels > 200,
            "count {count} must draw red circle background"
        );
    }
}

#[cfg(target_os = "windows")]
#[test]
fn windows_taskbar_badge_hicon_and_com_init() {
    let bgra = render_taskbar_badge_bgra(7).expect("badge bgra");
    let hicon = unsafe {
        super::windows_taskbar_badge::create_hicon_from_bgra(&bgra, TASKBAR_BADGE_SIZE as i32)
    };
    assert!(
        !hicon.is_null(),
        "CreateIconIndirect must return a valid HICON"
    );
    unsafe {
        windows_sys::Win32::UI::WindowsAndMessaging::DestroyIcon(hicon);
    }
}
