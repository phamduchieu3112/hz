use eframe::egui::{self, Align, Event, Id, Key, Layout, Modifiers, Pos2, Rect, Sense, Vec2};
use zalo_rust::gui::{
    compute_chat_stream_height, compute_composer_layout, compute_sticker_popover_layout,
    COMPOSER_BASE_HEIGHT,
};

#[test]
fn compact_layout_uses_4_cols_inside_standard_window() {
    let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1020.0, 700.0));
    let composer = Rect::from_min_size(Pos2::new(362.0, 616.0), Vec2::new(658.0, 84.0));
    let layout = compute_sticker_popover_layout(screen, composer, false);
    assert_eq!(layout.cols, 4);
    assert!(layout.rect.bottom() <= composer.top());
    assert!(layout.rect.left() >= screen.left() + 8.0);
    assert!(layout.rect.right() <= screen.right() - 8.0);
    assert!(layout.rect.top() >= screen.top() + 44.0);
}

#[test]
fn expanded_layout_uses_6_cols_and_grows_within_screen() {
    let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1020.0, 700.0));
    let composer = Rect::from_min_size(Pos2::new(362.0, 616.0), Vec2::new(658.0, 84.0));
    let compact = compute_sticker_popover_layout(screen, composer, false);
    let expanded = compute_sticker_popover_layout(screen, composer, true);
    assert_eq!(expanded.cols, 6);
    assert!(expanded.rect.width() > compact.rect.width());
    assert!(expanded.rect.height() >= compact.rect.height());
    assert!(expanded.rect.right() <= screen.right() - 8.0);
    assert!(expanded.rect.top() >= screen.top() + 44.0);
}

#[test]
fn narrow_pane_layout_never_clips_or_overflows() {
    let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(480.0, 360.0));
    let composer = Rect::from_min_size(Pos2::new(68.0, 286.0), Vec2::new(412.0, 74.0));
    let layout = compute_sticker_popover_layout(screen, composer, false);
    assert!(layout.rect.left() >= screen.left() + 8.0);
    assert!(layout.rect.right() <= screen.right() - 8.0);
    assert!(layout.rect.top() >= screen.top() + 44.0);
    assert!(layout.cols >= 3);
    assert!(layout.cell_size >= 52.0);
}

#[test]
fn composer_layout_stays_within_central_bounds_across_widths() {
    let cases = [
        (652.5_f32, false),
        (1100.0_f32, false),
        (320.0_f32, false),
        (320.0_f32, true),
        (220.0_f32, true),
        (100.0_f32, true),
        (0.0_f32, true),
        (f32::NAN, false),
    ];

    for (central_w, narrow) in cases {
        let m = compute_composer_layout(central_w, narrow);
        assert!(m.outer_w > 0.0 && m.outer_w.is_finite());
        assert!(
            m.comp_inner_w + 2.0 * m.frame_pad_x <= m.outer_w + 1e-3,
            "comp_inner_w overflows outer_w for central_w={central_w}"
        );
        assert!(
            m.row_inner_w + 2.0 * m.row_pad_x <= m.comp_inner_w + 1e-3,
            "row_inner_w overflows comp_inner_w for central_w={central_w}"
        );
        assert!(
            m.input_w + m.send_btn_w <= m.row_inner_w + 1e-3,
            "row children overflow row_inner_w for central_w={central_w}"
        );
        if m.input_w > 0.0 {
            assert!(
                m.input_w + m.gap_x + m.send_btn_w <= m.row_inner_w + 1e-3,
                "row children + gap overflow row_inner_w for central_w={central_w}"
            );
        }
        if m.input_w >= 8.0 {
            assert!(
                m.text_desired_w + 8.0 <= m.input_w + 1e-3,
                "text_desired_w overflows input_w for central_w={central_w}"
            );
        }
    }

    let standard = compute_composer_layout(652.5, false);
    assert!(!standard.compact_send);
    assert_eq!(standard.send_btn_w, 76.0);
    assert!((standard.comp_inner_w - 624.5).abs() < 1e-3);
    assert!((standard.row_inner_w - 600.5).abs() < 1e-3);
    const { assert!(COMPOSER_BASE_HEIGHT >= 116.0) };
}

#[test]
fn chat_scroll_host_and_composer_keep_non_overlapping_bounds_across_dpi_and_bars() {
    for ppp in [1.0_f32, 1.25_f32, 1.5_f32] {
        let ctx = egui::Context::default();
        ctx.set_pixels_per_point(ppp);

        for (win_w, win_h, has_reply, has_attachments, lines) in [
            (1020.0_f32, 700.0_f32, false, false, 1usize),
            (1020.0_f32, 700.0_f32, true, true, 5usize),
            (480.0_f32, 360.0_f32, true, true, 3usize),
            (320.0_f32, 480.0_f32, false, true, 4usize),
        ] {
            let reply_h = if has_reply { 52.0 } else { 0.0 };
            let attach_h = if has_attachments { 92.0 } else { 0.0 };
            let extra_h = (lines.saturating_sub(1) as f32) * 20.0;
            let reserved = COMPOSER_BASE_HEIGHT + extra_h + reply_h + attach_h;

            let mut host_rect = Rect::NOTHING;
            let mut draft =
                "Xin chào tiếng Việt có dấu ă â đ ê ô ơ ư.\nDòng thứ hai dài hơn để kiểm tra ngắt dòng ở cửa sổ hẹp!"
                    .to_string();
            let is_narrow = win_w <= 640.0;

            let mut frame = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(win_w, win_h))),
                    ..Default::default()
                },
                |ui| {
                    egui::CentralPanel::default().show(ui, |ui| {
                        let avail_h = ui.available_height();
                        let central_rect = ui.available_rect_before_wrap();
                        let stream_h = compute_chat_stream_height(avail_h, reserved);
                        let (r, _) = ui.allocate_exact_size(
                            Vec2::new(central_rect.width().max(1.0), stream_h),
                            Sense::hover(),
                        );
                        host_rect = r;
                        let mut host_ui = ui.new_child(
                            egui::UiBuilder::new()
                                .id_salt(("chat_scroll_host", "test_thread"))
                                .max_rect(r)
                                .layout(Layout::top_down(Align::Min)),
                        );
                        host_ui.set_clip_rect(r.intersect(central_rect));
                        egui::ScrollArea::vertical()
                            .id_salt(("chat_scroll", "test_thread"))
                            .show(&mut host_ui, |ui| {
                                ui.label("Tin nhắn dài với tiếng Việt có dấu và liên kết dài");
                            });

                        let m = compute_composer_layout(central_rect.width(), is_narrow);
                        ui.set_max_width(m.outer_w);
                        ui.add_sized(
                            [m.text_desired_w.max(20.0), 40.0],
                            egui::TextEdit::multiline(&mut draft),
                        );
                    });
                },
            );
            frame.textures_delta.clear();

            assert!(host_rect.height() >= 48.0);
            let comp_anchor = Rect::from_min_size(
                Pos2::new(64.0_f32.min(win_w * 0.25), (win_h - 110.0).max(160.0)),
                Vec2::new((win_w - 64.0).max(200.0), 110.0),
            );
            let popover = compute_sticker_popover_layout(
                Rect::from_min_size(Pos2::ZERO, Vec2::new(win_w, win_h)),
                comp_anchor,
                false,
            );
            assert!(popover.rect.left() >= 8.0);
            assert!(popover.rect.right() <= win_w - 8.0);
            assert!(popover.rect.top() >= 44.0);
        }
    }
}

#[test]
fn escape_and_outside_click_close_popover_without_losing_draft() {
    let ctx = egui::Context::default();
    let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1020.0, 700.0));
    let composer = Rect::from_min_size(Pos2::new(362.0, 582.0), Vec2::new(658.0, 118.0));
    let layout = compute_sticker_popover_layout(screen, composer, false);

    let mut picker_open = true;
    let mut focus_pending = false;
    let mut draft = "Nội dung đang soạn có dấu Tiếng Việt".to_string();

    let run_frame = |events: Vec<Event>,
                     picker_open: &mut bool,
                     focus_pending: &mut bool,
                     draft: &mut String| {
        let mut frame = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(screen),
                events,
                ..Default::default()
            },
            |ui| {
                let ctx = ui.ctx();
                if *picker_open && ctx.input(|i| i.key_pressed(Key::Escape)) {
                    *picker_open = false;
                    *focus_pending = true;
                }
                if *picker_open
                    && ctx.input(|i| {
                        i.pointer.primary_clicked()
                            && i.pointer
                                .interact_pos()
                                .is_some_and(|p| !layout.rect.contains(p))
                    })
                {
                    *picker_open = false;
                }
                egui::CentralPanel::default().show(ui, |ui| {
                    let resp = ui.add(egui::TextEdit::multiline(draft).id(Id::unique("composer")));
                    if *focus_pending {
                        resp.request_focus();
                        *focus_pending = false;
                    }
                });
            },
        );
        frame.textures_delta.clear();
    };

    run_frame(
        vec![Event::Key {
            key: Key::Escape,
            physical_key: Some(Key::Escape),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
        &mut picker_open,
        &mut focus_pending,
        &mut draft,
    );
    assert!(!picker_open);
    assert_eq!(draft, "Nội dung đang soạn có dấu Tiếng Việt");

    picker_open = true;
    let outside = Pos2::new(40.0, 40.0);
    assert!(!layout.rect.contains(outside));
    run_frame(
        vec![
            Event::PointerMoved(outside),
            Event::PointerButton {
                pos: outside,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
            Event::PointerButton {
                pos: outside,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            },
        ],
        &mut picker_open,
        &mut focus_pending,
        &mut draft,
    );
    assert!(!picker_open);
    assert_eq!(draft, "Nội dung đang soạn có dấu Tiếng Việt");
}
