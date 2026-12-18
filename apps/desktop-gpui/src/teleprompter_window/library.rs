use super::*;
use store::PrompterScript;
use tr::dialog::teleprompter::assist;
use tr::dialog::teleprompter::library as copy;

pub(super) struct ScriptLibrary {
    pub(super) open: bool,
    pub(super) title: Entity<ui::TextInputState>,
    pub(super) search: Entity<ui::TextInputState>,
    pending_delete: Option<usize>,
    scroll: ScrollHandle,
    _events: [gpui::Subscription; 2],
}

impl ScriptLibrary {
    pub(super) fn new(
        title: &str,
        window: &mut Window,
        cx: &mut Context<TeleprompterWindow>,
    ) -> Self {
        let title = cx.new(|cx| {
            let mut input = ui::TextInputState::single_line(window, cx);
            input.set_text(title.to_owned(), cx);
            input
        });
        let search = cx.new(|cx| ui::TextInputState::single_line(window, cx));
        let title_events = cx.subscribe_in(
            &title,
            window,
            |this, input, event: &ui::TextInputEvent, window, cx| match event {
                ui::TextInputEvent::Changed => {
                    this.state.current.title = input.read(cx).text().to_string();
                    this.touch(TeleprompterState::SCRIPT_TITLE, window, cx);
                    cx.notify();
                }
                ui::TextInputEvent::Confirmed | ui::TextInputEvent::Cancelled => {
                    this.focus_root(window, cx)
                }
                _ => {}
            },
        );
        let search_events = cx.subscribe_in(
            &search,
            window,
            |this, _, event: &ui::TextInputEvent, window, cx| match event {
                ui::TextInputEvent::Changed => {
                    this.library.pending_delete = None;
                    this.library.scroll.set_offset(point(px(0.), px(0.)));
                    cx.notify();
                }
                ui::TextInputEvent::Cancelled => this.dismiss_library(window, cx),
                _ => {}
            },
        );
        Self {
            open: false,
            title,
            search,
            pending_delete: None,
            scroll: ScrollHandle::new(),
            _events: [title_events, search_events],
        }
    }
}

fn display_title(script: &PrompterScript) -> String {
    let title = script.title.trim();
    let title = if title.is_empty() {
        script
            .text
            .trim()
            .lines()
            .next()
            .unwrap_or(copy::untitled())
    } else {
        title
    };
    title.chars().take(64).collect()
}

fn matches_search(script: &PrompterScript, query: &str) -> bool {
    query.is_empty()
        || script.title.to_lowercase().contains(query)
        || script.text.to_lowercase().contains(query)
}

impl TeleprompterWindow {
    pub(super) fn open_library(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.ai_open || self.library.open {
            return;
        }
        self.ensure_editing_space(window, cx);
        self.stop_follow();
        self.stop_playback();
        self.glide = None;
        self.play_menu_open = false;
        self.library.open = true;
        self.library.pending_delete = None;
        self.library.scroll.set_offset(point(px(0.), px(0.)));
        self.library
            .search
            .update(cx, |input, cx| input.set_text("", cx));
        self.focus_root(window, cx);
        cx.notify();
    }

    pub(super) fn dismiss_library(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.library.pending_delete.take().is_none() {
            self.library.open = false;
            self.focus_root(window, cx);
        }
        cx.notify();
    }

    fn sync_script(&mut self, editing: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.editing = editing || !self.has_script();
        self.clicked_offset = None;
        self.resize_anchor = None;
        self.toast = None;
        self.restart(cx);
        self.script_input.update(cx, |input, cx| {
            input.set_text("", cx);
            input.set_text(self.state.current.text.clone(), cx);
            input.place_cursor(0, cx);
            input.set_disabled(!self.editing, cx);
        });
        self.library.title.update(cx, |input, cx| {
            input.set_text("", cx);
            input.set_text(self.state.current.title.clone(), cx);
        });
        if !self.voice_mode_chosen {
            self.voice_mode =
                crate::settings_teleprompter::default_voice_follow(&self.state.current.text);
        }
        self.library.pending_delete = None;
        self.focus_root(window, cx);
        cx.notify();
    }

    fn save_library(&mut self, cx: &mut Context<Self>) {
        let mut save = self.save.borrow_mut();
        save.state = self.state.clone();
        save.keys.extend([
            TeleprompterState::SCRIPT,
            TeleprompterState::SCRIPT_TITLE,
            TeleprompterState::SCRIPT_BACKUP,
            TeleprompterState::OTHER_SCRIPTS,
        ]);
        save.flush();
        cx.notify();
    }

    fn choose_script(
        &mut self,
        index: usize,
        editing: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.state.select_script(index) {
            return;
        }
        if index > 0 {
            self.save_library(cx);
        }
        self.library.open = false;
        self.sync_script(editing, window, cx);
    }

    fn create_script(
        &mut self,
        source: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let script = if let Some(index) = source {
            let Some(source) = self.state.scripts().nth(index) else {
                return;
            };
            PrompterScript {
                title: copy::copy_title(display_title(source)).to_string(),
                text: source.text.clone(),
                backup: String::new(),
            }
        } else {
            PrompterScript::default()
        };
        self.state.insert_script(script);
        self.save_library(cx);
        self.library.open = false;
        self.sync_script(true, window, cx);
        self.library
            .title
            .update(cx, |input, cx| input.focus_and_select_all(window, cx));
    }

    fn delete_script(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.library.pending_delete.take() != Some(index) || !self.state.delete_script(index) {
            return;
        }
        self.save_library(cx);
        if index == 0 {
            self.sync_script(false, window, cx);
        }
        cx.notify();
    }

    pub(super) fn library_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        ui::Button::plain(
            &self.theme,
            "prompter-library",
            ui::ButtonVariant::Gray,
            ui::ButtonSize::Sm,
        )
        .radius(px(8.))
        .height(px(25.))
        .icon(if self.library.open {
            "icons/arrow-left.svg"
        } else {
            "icons/book-open.svg"
        })
        .label(if self.library.open {
            tr::common::back()
        } else {
            copy::scripts()
        })
        .on_click(cx.listener(|this, _, window, cx| {
            if this.library.open {
                this.library.pending_delete = None;
                this.dismiss_library(window, cx);
            } else {
                this.open_library(window, cx);
            }
        }))
    }

    pub(super) fn current_title(&self) -> String {
        display_title(&self.state.current)
    }

    pub(super) fn render_library(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        self.library
            .search
            .update(cx, |input, _| input.set_placeholder(copy::search()));
        let theme = self.theme;
        let query = self.library.search.read(cx).text().trim().to_lowercase();
        let mut list = div()
            .id("script-list")
            .flex_1()
            .min_h_0()
            .track_scroll(&self.library.scroll)
            .overflow_y_scroll();
        let mut count = 0;
        for (index, script) in self.state.scripts().enumerate() {
            if matches_search(script, &query) {
                list = list.child(self.script_row(index, script, cx));
                count += 1;
            }
        }
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .px(px(14.))
            .pb(px(12.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .py(px(10.))
                    .child(
                        ui::TextInput::search(&theme, "script-search", &self.library.search)
                            .height(px(30.)),
                    )
                    .child(
                        ui::Button::plain(
                            &theme,
                            "new-script",
                            ui::ButtonVariant::Primary,
                            ui::ButtonSize::Sm,
                        )
                        .icon("icons/plus.svg")
                        .label(copy::new_script())
                        .on_click(
                            cx.listener(|this, _, window, cx| this.create_script(None, window, cx)),
                        ),
                    ),
            )
            .child(list.when(count == 0, |list| {
                list.child(
                    div()
                        .text_center()
                        .mt(px(24.))
                        .text_size(px(13.))
                        .text_color(theme.gray_10)
                        .child(copy::empty()),
                )
            }))
            .into_any_element()
    }

    fn script_row(
        &self,
        index: usize,
        script: &PrompterScript,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = self.theme;
        let selected = index == 0;
        let deleting = self.library.pending_delete == Some(index);
        let words = count_words(&script.text);
        let estimate = assist::estimate(
            format_duration(remaining_seconds(words, self.state.words_per_minute, 0.)),
            words,
        );
        let preview: String = script.text.trim().chars().take(100).collect();
        let icon = |id: &'static str, path: &'static str, label: &'static str| {
            ui::IconButton::body(&theme, (id, index), path)
                .size(px(28.))
                .icon_size(px(15.))
                .accessible_name(label)
        };
        div()
            .id(("prompter-script", index))
            .rounded(px(10.))
            .flex()
            .items_center()
            .gap(px(4.))
            .px(px(10.))
            .mb(px(4.))
            .when(selected, |row| row.bg(theme.tile_selected_bg()))
            .hover(move |row| {
                row.bg(Hsla::from(if selected {
                    theme.blue_4
                } else {
                    theme.gray_3
                }))
            })
            .child(
                div()
                    .id(("read-script", index))
                    .cursor_pointer()
                    .flex()
                    .flex_col()
                    .py(px(10.))
                    .gap(px(4.))
                    .flex_1()
                    .min_w_0()
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.choose_script(index, false, window, cx)
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(7.))
                            .when(selected, |row| {
                                row.child(
                                    svg()
                                        .path("icons/check.svg")
                                        .size(px(14.))
                                        .flex_shrink_0()
                                        .text_color(theme.blue_11),
                                )
                            })
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(px(14.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(display_title(script)),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_size(px(11.))
                                    .text_color(theme.gray_10)
                                    .child(estimate),
                            ),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(px(12.))
                            .text_color(if deleting {
                                theme.red_11
                            } else {
                                theme.gray_11
                            })
                            .child(if deleting {
                                copy::confirm().to_owned()
                            } else if preview.is_empty() {
                                copy::blank().to_owned()
                            } else {
                                preview.replace(['\r', '\n'], " ")
                            }),
                    ),
            )
            .when(!deleting, |row| {
                row.child(
                    icon("edit-script", "icons/pencil.svg", assist::edit()).on_click(cx.listener(
                        move |this, _, window, cx| this.choose_script(index, true, window, cx),
                    )),
                )
                .child(
                    icon("copy-script", "icons/copy.svg", copy::duplicate()).on_click(cx.listener(
                        move |this, _, window, cx| this.create_script(Some(index), window, cx),
                    )),
                )
                .child(
                    icon("delete-script", "icons/trash.svg", copy::delete()).on_click(cx.listener(
                        move |this, _, _, cx| {
                            this.library.pending_delete = Some(index);
                            cx.notify();
                        },
                    )),
                )
            })
            .when(deleting, |row| {
                row.child(
                    self.button("cancel-delete", assist::cancel())
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.library.pending_delete = None;
                            cx.notify();
                        })),
                )
                .child(
                    ui::Button::plain(
                        &theme,
                        "confirm-delete",
                        ui::ButtonVariant::Destructive,
                        ui::ButtonSize::Sm,
                    )
                    .label(copy::delete())
                    .on_click(
                        cx.listener(move |this, _, window, cx| {
                            this.delete_script(index, window, cx)
                        }),
                    ),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Modifiers, VisualTestContext, size};

    struct TestPrompter(Entity<TeleprompterWindow>);

    impl Render for TestPrompter {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            self.0.update(cx, |view, cx| {
                view.render_content(window, cx).into_any_element()
            })
        }
    }

    struct TestStore(tempfile::TempDir);

    impl TestStore {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("store");
            std::fs::write(
                &path,
                serde_json::json!({
                    "teleprompter": {
                        "script": "旧稿第一句。\n第二句。",
                        "scriptBackup": "旧稿原文",
                        "defaultVoiceFollow": false,
                        "windowOpacityPercent": 125
                    },
                    "other": "untouched"
                })
                .to_string(),
            )
            .unwrap();
            store::set_test_tauri_store_path(Some(path));
            Self(dir)
        }
    }

    impl Drop for TestStore {
        fn drop(&mut self) {
            store::set_test_tauri_store_path(None);
        }
    }

    #[gpui::test]
    fn edits_survive_fast_switch_copy_delete_and_reload(cx: &mut gpui::TestAppContext) {
        let dir = TestStore::new();
        cx.update(RecordingSession::init);
        let window = cx.open_window(size(px(420.), px(320.)), |window, cx| {
            TestPrompter(cx.new(|cx| TeleprompterWindow::with_theme(window, cx, Theme::light())))
        });
        let view = window.read_with(cx, |view, _| view.0.clone()).unwrap();
        let mut visual = VisualTestContext::from_window(window.into(), cx);
        visual.update(|window, cx| {
            view.update(cx, |view, cx| {
                assert_eq!(view.current_title(), "旧稿第一句。");
                assert_eq!(view.background_alpha(), 1.);
                view.playback_state.requested = true;
                view.open_library(window, cx);
                view.hotkey(0, window, cx);
                assert!(!view.is_playing());
                view.create_script(None, window, cx);
                view.library.title.update(cx, |input, cx| {
                    input.set_text("第二篇", cx);
                    cx.emit(ui::TextInputEvent::Changed);
                });
                view.type_script("Test 正文", window, cx);
            });
        });
        visual.update(|window, cx| {
            view.update(cx, |view, cx| {
                assert_eq!(view.state.current.title, "第二篇");
                assert!(matches_search(&view.state.current, "test"));
                assert!(matches_search(&view.state.current, "二篇"));
                assert!(!matches_search(&view.state.current, "原文"));
                view.open_library(window, cx);
                view.choose_script(1, false, window, cx);
                assert_eq!(view.state.current.backup, "旧稿原文");
                assert_eq!(view.script_input.read(cx).selection(), 0..0);
                assert_eq!(view.position, 0.);
                view.open_library(window, cx);
                view.create_script(Some(0), window, cx);
                assert_eq!(view.state.current.text, "旧稿第一句。\n第二句。");
                assert!(view.state.current.backup.is_empty());
                view.open_library(window, cx);
                view.delete_script(0, window, cx);
                assert_eq!(view.state.scripts().count(), 3);
                view.library.pending_delete = Some(0);
                view.delete_script(0, window, cx);
                assert_eq!(view.state.current.backup, "旧稿原文");
                view.choose_script(1, false, window, cx);
                assert_eq!(view.script_input.read(cx).text(), "Test 正文");
                assert!(!view.editing);
            });
        });
        visual.run_until_parked();
        visual.executor().advance_clock(SAVE_DEBOUNCE);
        let mut reloaded = TeleprompterState::load();
        assert_eq!(reloaded.current.title, "第二篇");
        assert_eq!(reloaded.current.text, "Test 正文");
        assert!(reloaded.current.backup.is_empty());
        assert_eq!(reloaded.other_scripts[0].backup, "旧稿原文");
        assert!(!reloaded.delete_script(2));
        assert!(reloaded.delete_script(1));
        assert!(reloaded.delete_script(0));
        assert_eq!(reloaded.current, PrompterScript::default());
        let stored: serde_json::Value =
            serde_json::from_slice(&std::fs::read(dir.0.path().join("store")).unwrap()).unwrap();
        assert_eq!(stored["other"], "untouched");
        assert_eq!(stored["teleprompter"]["defaultVoiceFollow"], false);
    }

    #[gpui::test]
    fn transparency_drag_and_resize_at_minimum_width(cx: &mut gpui::TestAppContext) {
        let _store = TestStore::new();
        cx.update(RecordingSession::init);
        let window = cx.open_window(size(px(420.), px(320.)), |window, cx| {
            TestPrompter(cx.new(|cx| TeleprompterWindow::with_theme(window, cx, Theme::light())))
        });
        let view = window.read_with(cx, |view, _| view.0.clone()).unwrap();
        let mut visual = VisualTestContext::from_window(window.into(), cx);
        let draw = |visual: &mut VisualTestContext| {
            visual.update(|window, cx| {
                window.refresh();
                window.draw(cx).clear();
            });
        };
        draw(&mut visual);
        let track = view.read_with(cx, |view, _| view.transparency_track.get().unwrap());
        assert!(track.left() > px(80.) && track.right() <= px(420.));
        let start = track.center();
        visual.simulate_mouse_down(start, MouseButton::Left, Modifiers::none());
        draw(&mut visual);
        assert_eq!(view.read_with(cx, |view, _| view.background_alpha()), 0.5);
        let end = point(track.right() + px(8.), start.y);
        visual.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
        visual.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
        draw(&mut visual);
        view.read_with(cx, |view, _| {
            assert!(view.drag.is_none());
            assert_eq!(view.background_alpha(), 0.);
            assert_eq!(view.state.words_per_minute, 150);
        });
        let grip = visual.debug_bounds("prompter-resize").unwrap().center();
        let to = point(grip.x + px(105.), grip.y - px(32.));
        visual.simulate_mouse_down(grip, MouseButton::Left, Modifiers::none());
        draw(&mut visual);
        visual.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
        visual.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        visual.update(|window, cx| {
            assert_eq!(window.bounds().size, size(px(525.), px(288.)));
            view.update(cx, |view, cx| {
                view.open_library(window, cx);
                assert_eq!(view.background_alpha(), 1.);
                view.flush_pending_saves(cx).unwrap();
            });
        });
        draw(&mut visual);
        assert_eq!(TeleprompterState::load().window_opacity_percent, 0);
    }
}
