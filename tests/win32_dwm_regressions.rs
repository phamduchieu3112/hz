use zalo_rust::gui::{
    compute_win32_frameless_hit_test, dispatch_win32_frameless_nchittest, step_win32_nc_max_button,
    step_win32_nc_max_hover, FramelessHitTestParams,
};

const HTCLIENT: isize = 1;
const HTMAXBUTTON: isize = 9;
const HTLEFT: isize = 10;
const HTRIGHT: isize = 11;
const HTTOP: isize = 12;
const HTTOPLEFT: isize = 13;
const HTTOPRIGHT: isize = 14;
const HTBOTTOM: isize = 15;
const HTBOTTOMLEFT: isize = 16;
const HTBOTTOMRIGHT: isize = 17;

const WM_NCMOUSEMOVE: u32 = 0x00A0;
const WM_NCLBUTTONDOWN: u32 = 0x00A1;
const WM_NCLBUTTONUP: u32 = 0x00A2;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_NCMOUSELEAVE: u32 = 0x02A2;

fn base_params() -> FramelessHitTestParams {
    FramelessHitTestParams {
        left: 100,
        top: 100,
        right: 1100,
        bottom: 800,
        border_px: 6,
        corner_px: 10,
        reserve_top_right_px: 180,
        title_reserve_h_px: 34,
    }
}

#[test]
fn returns_htclient_when_cursor_is_in_interior() {
    let params = base_params();
    assert_eq!(
        compute_win32_frameless_hit_test(&params, 600, 450),
        HTCLIENT
    );
}

#[test]
fn returns_htclient_when_cursor_is_outside_bounds() {
    let params = base_params();
    assert_eq!(compute_win32_frameless_hit_test(&params, 50, 450), HTCLIENT);
    assert_eq!(
        compute_win32_frameless_hit_test(&params, 1100, 450),
        HTCLIENT
    );
    assert_eq!(compute_win32_frameless_hit_test(&params, 600, 99), HTCLIENT);
    assert_eq!(
        compute_win32_frameless_hit_test(&params, 600, 800),
        HTCLIENT
    );
}

#[test]
fn returns_edge_hit_codes_when_cursor_is_on_restored_edges() {
    let params = base_params();
    assert_eq!(compute_win32_frameless_hit_test(&params, 100, 450), HTLEFT);
    assert_eq!(
        compute_win32_frameless_hit_test(&params, 1099, 450),
        HTRIGHT
    );
    assert_eq!(compute_win32_frameless_hit_test(&params, 400, 100), HTTOP);
    assert_eq!(
        compute_win32_frameless_hit_test(&params, 400, 799),
        HTBOTTOM
    );
}

#[test]
fn returns_corner_hit_codes_when_cursor_is_on_restored_corners() {
    let params = base_params();
    assert_eq!(
        compute_win32_frameless_hit_test(&params, 101, 101),
        HTTOPLEFT
    );
    assert_eq!(
        compute_win32_frameless_hit_test(&params, 101, 798),
        HTBOTTOMLEFT
    );
    assert_eq!(
        compute_win32_frameless_hit_test(&params, 1098, 798),
        HTBOTTOMRIGHT
    );

    let no_reserve = FramelessHitTestParams {
        reserve_top_right_px: 0,
        title_reserve_h_px: 0,
        ..params
    };
    assert_eq!(
        compute_win32_frameless_hit_test(&no_reserve, 1098, 101),
        HTTOPRIGHT
    );
}

#[test]
fn resolves_overlapping_corner_bands_by_nearest_edge_when_window_is_narrow() {
    let narrow = FramelessHitTestParams {
        left: 0,
        top: 0,
        right: 12,
        bottom: 100,
        border_px: 4,
        corner_px: 10,
        reserve_top_right_px: 0,
        title_reserve_h_px: 0,
    };
    assert_eq!(compute_win32_frameless_hit_test(&narrow, 9, 0), HTTOPRIGHT);
    assert_eq!(compute_win32_frameless_hit_test(&narrow, 2, 0), HTTOPLEFT);
    assert_eq!(
        compute_win32_frameless_hit_test(&narrow, 9, 99),
        HTBOTTOMRIGHT
    );
    // Exact horizontal midpoint (dist_left == 5, dist_right == 6) breaks deterministically to left.
    assert_eq!(compute_win32_frameless_hit_test(&narrow, 5, 0), HTTOPLEFT);
}

#[test]
fn returns_htclient_when_cursor_is_over_top_right_titlebar_controls() {
    let params = base_params();
    assert_eq!(
        compute_win32_frameless_hit_test(&params, 1099, 100),
        HTCLIENT
    );
    assert_eq!(
        compute_win32_frameless_hit_test(&params, 920, 120),
        HTCLIENT
    );
}

#[test]
fn returns_corner_hit_codes_when_window_uses_negative_monitor_coordinates() {
    let neg = FramelessHitTestParams {
        left: -1920,
        top: -200,
        right: -920,
        bottom: 500,
        ..base_params()
    };
    assert_eq!(
        compute_win32_frameless_hit_test(&neg, -1919, -199),
        HTTOPLEFT
    );
    assert_eq!(
        compute_win32_frameless_hit_test(&neg, -921, 499),
        HTBOTTOMRIGHT
    );
}

#[test]
fn returns_htleft_when_nchittest_dispatches_restored_left_edge() {
    let params = base_params();
    assert_eq!(
        dispatch_win32_frameless_nchittest(HTCLIENT, true, false, &params, None, 100, 450),
        HTLEFT
    );
}

#[test]
fn returns_htclient_when_nchittest_dispatches_maximized_left_edge() {
    let params = base_params();
    assert_eq!(
        dispatch_win32_frameless_nchittest(HTCLIENT, true, true, &params, None, 100, 450),
        HTCLIENT
    );
}

#[test]
fn returns_htmaxbutton_when_nchittest_dispatches_over_maximize_button() {
    let params = base_params();
    // Custom title bar order from right: Close [1054..1100), Max [1008..1054), Min [962..1008).
    let max_btn = Some((1008, 100, 1054, 132));
    assert_eq!(
        dispatch_win32_frameless_nchittest(HTCLIENT, true, false, &params, max_btn, 1030, 116),
        HTMAXBUTTON
    );
    assert_eq!(
        dispatch_win32_frameless_nchittest(HTCLIENT, true, true, &params, max_btn, 1030, 116),
        HTMAXBUTTON
    );
    assert_eq!(
        dispatch_win32_frameless_nchittest(HTCLIENT, true, false, &params, max_btn, 1075, 116),
        HTCLIENT
    );
    assert_eq!(
        dispatch_win32_frameless_nchittest(HTCLIENT, true, false, &params, max_btn, 985, 116),
        HTCLIENT
    );
}

#[test]
fn toggles_maximize_once_when_nc_max_button_clicked_and_ignores_cancelled_release() {
    let mut pressed = false;
    assert_eq!(
        step_win32_nc_max_button(&mut pressed, WM_NCLBUTTONDOWN, HTMAXBUTTON as usize),
        (true, false)
    );
    assert!(pressed);
    assert_eq!(
        step_win32_nc_max_button(&mut pressed, WM_NCLBUTTONUP, HTMAXBUTTON as usize),
        (true, true)
    );
    assert!(!pressed);

    // Pressing on HTMAXBUTTON and releasing in client area must not toggle.
    assert_eq!(
        step_win32_nc_max_button(&mut pressed, WM_NCLBUTTONDOWN, HTMAXBUTTON as usize),
        (true, false)
    );
    assert_eq!(
        step_win32_nc_max_button(&mut pressed, WM_LBUTTONUP, 0),
        (false, false)
    );
    assert!(!pressed);
}

#[test]
fn returns_htclient_on_minimize_when_maximized_client_origin_is_inset_from_window_rect() {
    let maximized_window_rect = FramelessHitTestParams {
        left: -8,
        top: -8,
        right: 1928,
        bottom: 1048,
        border_px: 6,
        corner_px: 10,
        reserve_top_right_px: 180,
        title_reserve_h_px: 34,
    };
    // Client origin is (0, 0) even though GetWindowRect starts at (-8, -8).
    // Maximize button rect in client/screen coordinates: [1828..1874, 0..32).
    let max_btn_from_client_origin = Some((1828, 0, 1874, 32));
    // Right edge of Minimize button (x = 1827) must remain HTCLIENT.
    assert_eq!(
        dispatch_win32_frameless_nchittest(
            HTCLIENT,
            true,
            true,
            &maximized_window_rect,
            max_btn_from_client_origin,
            1827,
            16,
        ),
        HTCLIENT
    );
    // Inside Maximize button (x = 1828) must return HTMAXBUTTON.
    assert_eq!(
        dispatch_win32_frameless_nchittest(
            HTCLIENT,
            true,
            true,
            &maximized_window_rect,
            max_btn_from_client_origin,
            1828,
            16,
        ),
        HTMAXBUTTON
    );
}

#[test]
fn tracks_nc_max_hover_state_when_entering_and_leaving_htmaxbutton() {
    let mut hovered = false;
    assert_eq!(
        step_win32_nc_max_hover(&mut hovered, WM_NCMOUSEMOVE, HTMAXBUTTON as usize),
        (true, true)
    );
    assert!(hovered);

    // Repeating WM_NCMOUSEMOVE inside HTMAXBUTTON must not re-arm or trigger redundant repaints.
    assert_eq!(
        step_win32_nc_max_hover(&mut hovered, WM_NCMOUSEMOVE, HTMAXBUTTON as usize),
        (false, false)
    );
    assert!(hovered);

    // Moving to another non-client hit-test area clears hover.
    assert_eq!(
        step_win32_nc_max_hover(&mut hovered, WM_NCMOUSEMOVE, HTTOP as usize),
        (true, false)
    );
    assert!(!hovered);

    // Re-entering HTMAXBUTTON then moving into client area clears hover.
    assert_eq!(
        step_win32_nc_max_hover(&mut hovered, WM_NCMOUSEMOVE, HTMAXBUTTON as usize),
        (true, true)
    );
    assert_eq!(
        step_win32_nc_max_hover(&mut hovered, WM_MOUSEMOVE, 0),
        (true, false)
    );
    assert!(!hovered);

    // Leaving the non-client area via WM_NCMOUSELEAVE also clears hover.
    assert_eq!(
        step_win32_nc_max_hover(&mut hovered, WM_NCMOUSEMOVE, HTMAXBUTTON as usize),
        (true, true)
    );
    assert_eq!(
        step_win32_nc_max_hover(&mut hovered, WM_NCMOUSELEAVE, 0),
        (true, false)
    );
    assert!(!hovered);
}
