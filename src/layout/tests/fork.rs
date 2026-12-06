use super::*;

fn fixed_width_options(anchor_right_on_shrink: bool) -> Options {
    Options {
        layout: niri_config::Layout {
            default_column_width: Some(PresetSize::Fixed(500)),
            anchor_right_on_shrink,
            ..Default::default()
        },
        ..Default::default()
    }
}

fn three_fixed_columns() -> Vec<Op> {
    let mut ops = vec![Op::AddOutput(1)];
    for id in 1..=3 {
        ops.push(Op::AddWindow {
            params: TestWindowParams::new(id),
        });
        ops.push(Op::Communicate(id));
    }
    ops.push(Op::CompleteAnimations);
    ops
}

fn shrink_active_to_300() -> [Op; 3] {
    [
        Op::SetWindowWidth {
            id: None,
            change: SizeChange::SetFixed(300),
        },
        Op::Communicate(3),
        Op::CompleteAnimations,
    ]
}

fn view_pos(layout: &Layout<TestWindow>) -> f64 {
    layout.active_workspace().unwrap().scrolling().view_pos()
}

#[test]
fn shrinking_flush_right_column_keeps_left_edge_by_default() {
    let mut layout = check_ops_with_options(fixed_width_options(false), three_fixed_columns());

    // Third column spans 1032..1532, right-aligned with a 16 px gap in a 1280 px view.
    assert_eq!(view_pos(&layout), 268.);

    check_ops_on_layout(&mut layout, shrink_active_to_300());
    assert_eq!(view_pos(&layout), 268.);
}

#[test]
fn shrinking_flush_right_column_keeps_right_edge() {
    let mut layout = check_ops_with_options(fixed_width_options(true), three_fixed_columns());
    assert_eq!(view_pos(&layout), 268.);

    check_ops_on_layout(&mut layout, shrink_active_to_300());

    // Third column now spans 1032..1332 and stays right-aligned.
    assert_eq!(view_pos(&layout), 1332. + 16. - 1280.);
}

#[test]
fn shrinking_right_anchored_column_stops_at_first_column() {
    let ops = [
        Op::AddOutput(1),
        Op::AddWindow {
            params: TestWindowParams::new(1),
        },
        Op::Communicate(1),
        Op::AddWindow {
            params: TestWindowParams::new(2),
        },
        Op::Communicate(2),
        Op::SetWindowWidth {
            id: None,
            change: SizeChange::SetFixed(1000),
        },
        Op::Communicate(2),
        Op::CompleteAnimations,
        Op::SetWindowWidth {
            id: None,
            change: SizeChange::SetFixed(100),
        },
        Op::Communicate(2),
        Op::CompleteAnimations,
    ];

    let layout = check_ops_with_options(fixed_width_options(true), ops);
    assert_eq!(view_pos(&layout), -16.);
}

/// Builds `shell (300) | nvim (filler) | browser (640)` with the browser focused.
fn filler_layout_ops() -> Vec<Op> {
    let mut filler = TestWindowParams::new(2);
    filler.rules = Some(ResolvedWindowRules {
        filler: Some(true),
        ..Default::default()
    });

    let set_width = |width| Op::SetWindowWidth {
        id: None,
        change: SizeChange::SetFixed(width),
    };

    vec![
        Op::AddOutput(1),
        Op::AddWindow {
            params: TestWindowParams::new(1),
        },
        set_width(300),
        Op::Communicate(1),
        Op::AddWindow { params: filler },
        Op::Communicate(2),
        Op::AddWindow {
            params: TestWindowParams::new(3),
        },
        set_width(640),
        Op::Communicate(3),
        Op::Communicate(2),
        Op::CompleteAnimations,
    ]
}

fn window_width(layout: &Layout<TestWindow>, id: usize) -> i32 {
    layout
        .windows()
        .find(|(_, win)| *win.id() == id)
        .unwrap()
        .1
        .requested_size()
        .unwrap()
        .w
}

#[test]
fn filler_fills_space_left_of_focused_column() {
    let layout = check_ops_with_options(Options::default(), filler_layout_ops());

    // 1280 - 640 (browser) - 3 * 16 (gaps).
    assert_eq!(window_width(&layout, 2), 592);
    // Filler starts one gap from the left edge of the view.
    assert_eq!(view_pos(&layout), 300. + 16. - 16.);
}

#[test]
fn filler_fills_space_right_of_focused_column() {
    let mut layout = check_ops_with_options(Options::default(), filler_layout_ops());

    let ops = [
        Op::FocusColumnLeft,
        Op::FocusColumnLeft,
        Op::Communicate(2),
        Op::CompleteAnimations,
    ];
    check_ops_on_layout(&mut layout, ops);

    // 1280 - 300 (shell) - 3 * 16 (gaps).
    assert_eq!(window_width(&layout, 2), 932);
    assert_eq!(view_pos(&layout), -16.);
}

#[test]
fn filler_follows_neighbor_resize() {
    let mut layout = check_ops_with_options(Options::default(), filler_layout_ops());

    let ops = [
        Op::FocusColumnLeft,
        Op::FocusColumnLeft,
        Op::Communicate(2),
        Op::SetWindowWidth {
            id: None,
            change: SizeChange::SetFixed(400),
        },
        Op::Communicate(1),
        Op::Communicate(2),
        Op::CompleteAnimations,
    ];
    check_ops_on_layout(&mut layout, ops);

    assert_eq!(window_width(&layout, 2), 1280 - 400 - 48);
}

#[test]
fn focused_filler_keeps_its_width() {
    let mut layout = check_ops_with_options(Options::default(), filler_layout_ops());

    let ops = [Op::FocusColumnLeft, Op::CompleteAnimations];
    check_ops_on_layout(&mut layout, ops);

    assert_eq!(window_width(&layout, 2), 592);
}

#[test]
fn filler_is_left_alone_when_it_does_not_fit() {
    let mut layout = check_ops_with_options(Options::default(), filler_layout_ops());

    let ops = [
        Op::SetWindowWidth {
            id: None,
            change: SizeChange::SetFixed(1270),
        },
        Op::Communicate(3),
        Op::CompleteAnimations,
    ];
    check_ops_on_layout(&mut layout, ops);

    assert_eq!(window_width(&layout, 2), 592);
}

#[test]
fn toggle_column_filler_overrides_rule() {
    let mut layout = check_ops_with_options(Options::default(), filler_layout_ops());

    let ops = [
        Op::FocusColumnLeft,
        Op::ToggleColumnFiller,
        Op::FocusColumnRight,
        Op::SetWindowWidth {
            id: None,
            change: SizeChange::SetFixed(400),
        },
        Op::Communicate(3),
        Op::CompleteAnimations,
    ];
    check_ops_on_layout(&mut layout, ops);

    assert_eq!(window_width(&layout, 2), 592);
}
