use super::*;
use tr::dialog::teleprompter as copy;

#[derive(Clone, Copy)]
pub(super) enum Drag {
    Speed,
    Transparency,
    Resize(Point<Pixels>),
}

impl TeleprompterWindow {
    pub(super) fn background_alpha(&self) -> f32 {
        if self.editing || self.ai_open || self.library.open {
            1.
        } else {
            self.state.window_opacity_percent.min(100) as f32 / 100.
        }
    }

    pub(super) fn render_header(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = self.theme;
        let reading = !self.editing && !self.ai_open && !self.library.open;
        let paused = self.playback_state.recording_paused;
        let narrow = window.viewport_size().width < px(520.);
        let title = if paused {
            copy::paused().to_owned()
        } else if reading {
            self.current_title()
        } else {
            copy::hidden().to_owned()
        };
        let drag_region = div()
            .id("prompter-move")
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .h_full()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .cursor(gpui::CursorStyle::OpenHand)
            .text_size(px(11.))
            .text_color(if paused { theme.red_11 } else { theme.gray_11 })
            .child(
                svg()
                    .path("icons/grip-vertical.svg")
                    .size(px(14.))
                    .flex_shrink_0()
                    .text_color(theme.gray_9),
            )
            .child(div().truncate().min_w_0().child(title))
            .child(
                svg()
                    .path("icons/eye-off.svg")
                    .size(px(12.))
                    .flex_shrink_0()
                    .text_color(theme.gray_9),
            );
        #[cfg(not(target_os = "windows"))]
        let drag_region =
            drag_region.on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move());
        #[cfg(target_os = "windows")]
        let drag_region = drag_region.window_control_area(gpui::WindowControlArea::Drag);
        let header = div()
            .flex()
            .items_center()
            .w_full()
            .h(px(HEADER_HEIGHT))
            .flex_shrink_0()
            .pl(px(if cfg!(target_os = "macos") { 82. } else { 10. }))
            .pr(px(if cfg!(target_os = "windows") { 0. } else { 16. }))
            .gap(px(8.))
            .rounded_t(px(theme.teleprompter_window_radius()))
            .bg(theme.header_bg())
            .when(!self.ai_open, |header| {
                header.child(self.library_button(cx))
            })
            .child(drag_region)
            .when(reading, |header| {
                let percent = 100 - self.state.window_opacity_percent;
                header.child(
                    div()
                        .flex()
                        .items_center()
                        .flex_shrink_0()
                        .gap(px(9.))
                        .text_size(px(11.))
                        .text_color(theme.gray_11)
                        .when(!narrow || !cfg!(target_os = "windows"), |row| {
                            row.child(copy::library::transparency())
                        })
                        .child(
                            ui::Slider::new(
                                "transparency",
                                percent as f32 / 100.,
                                self.transparency_track.clone(),
                            )
                            .row_width(px(if narrow { 56. } else { 78. }))
                            .track(px(4.), Theme::with_alpha(theme.gray_12, 0.16))
                            .fill(Hsla::from(theme.blue_9))
                            .thumb(px(12.), Hsla::from(theme.gray_12), None)
                            .on_drag_start(cx.listener(
                                |this, event: &MouseDownEvent, window, cx| {
                                    this.drag = Some(Drag::Transparency);
                                    this.update_drag(event.position, window, cx);
                                    cx.notify();
                                },
                            )),
                        )
                        .child(div().w(px(32.)).text_right().child(format!("{percent}%"))),
                )
            });
        #[cfg(target_os = "windows")]
        let header = header.child(ui::windows_caption_controls(
            theme,
            window.is_window_active(),
            window.is_maximized(),
            true,
            true,
        ));
        header
    }

    pub(super) fn render_resize_handle(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("prompter-resize")
            .debug_selector(|| "prompter-resize".into())
            .absolute()
            .bottom(px(2.))
            .right(px(2.))
            .size(px(22.))
            .flex()
            .items_center()
            .justify_center()
            .occlude()
            .cursor(gpui::CursorStyle::ResizeUpLeftDownRight)
            .child(
                svg()
                    .path("icons/grip.svg")
                    .size(px(15.))
                    .text_color(self.theme.gray_9),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                    let size = window.viewport_size();
                    this.drag = Some(Drag::Resize(point(
                        size.width - event.position.x,
                        size.height - event.position.y,
                    )));
                    cx.stop_propagation();
                    cx.notify();
                }),
            )
    }

    pub(super) fn update_drag(
        &mut self,
        position: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (track, key, value, range) = match self.drag {
            Some(Drag::Speed) => (
                &self.speed_track,
                TeleprompterState::WORDS_PER_MINUTE,
                &mut self.state.words_per_minute,
                (WPM_MIN, WPM_MAX, WPM_STEP),
            ),
            Some(Drag::Transparency) => (
                &self.transparency_track,
                TeleprompterState::WINDOW_OPACITY_PERCENT,
                &mut self.state.window_opacity_percent,
                (0., 100., 1.),
            ),
            Some(Drag::Resize(inset)) => {
                let min_height = if self.editing || self.library.open {
                    220.
                } else {
                    TELEPROMPTER_MIN_HEIGHT
                };
                let size = gpui::size(
                    (position.x + inset.x).max(px(TELEPROMPTER_MIN_WIDTH)),
                    (position.y + inset.y).max(px(min_height)),
                );
                if window.viewport_size() != size {
                    window.resize(size);
                }
                return;
            }
            None => return,
        };
        let Some(fraction) = track
            .get()
            .and_then(|bounds| ui::fraction_from_x(position.x, bounds))
        else {
            return;
        };
        let fraction = if matches!(self.drag, Some(Drag::Transparency)) {
            1. - fraction
        } else {
            fraction
        };
        let next = stepped(fraction, range.0, range.1, range.2) as u32;
        if next != *value {
            *value = next;
            self.touch(key, window, cx);
            cx.notify();
        }
    }

    pub(super) fn render_drag_layer(&self, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        self.drag?;
        let view = cx.entity().downgrade();
        Some(
            gpui::canvas(
                |_, _, _| (),
                move |_, (), window, _| {
                    let motion = view.clone();
                    window.on_mouse_event(
                        move |event: &gpui::MouseMoveEvent, phase, window, cx| {
                            if phase == gpui::DispatchPhase::Bubble {
                                let _ = motion.update(cx, |this, cx| {
                                    if event.dragging() {
                                        this.update_drag(event.position, window, cx);
                                    } else if this.drag.take().is_some() {
                                        cx.notify();
                                    }
                                });
                            }
                        },
                    );
                    window.on_mouse_event(move |event: &gpui::MouseUpEvent, phase, _, cx| {
                        if phase == gpui::DispatchPhase::Bubble && event.button == MouseButton::Left
                        {
                            let _ = view.update(cx, |this, cx| {
                                this.drag = None;
                                cx.notify();
                            });
                        }
                    });
                },
            )
            .absolute()
            .size_full()
            .into_any_element(),
        )
    }
}
