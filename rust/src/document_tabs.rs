//! Keep a separate editor (including history, recovery and tool state) per tab.
//! StartupView owns all editor entities. Editors only weakly reference it.
use super::*;
use crate::startup::StartupView;
use gpui_kit::{Div, WeakEntity};

impl EditorView {
    fn can_park(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.busy
            || self.create.saving
            || self.create.job.is_some()
            || self.ai_busy()
            || self.crop.is_some()
            || self.guided_mask_active()
            || self.image_trace_active()
            || !matches!(self.dialog, Dialog::None | Dialog::Recent)
        {
            self.status = "Finish the active edit or operation before switching tabs".into();
            cx.notify();
            return false;
        }
        if !self.finish_inline_text(true, window, cx) {
            return false;
        }
        self.finish_interaction(cx);
        self.dialog = Dialog::None;
        self.space_down = false;
        self.end_clip_inspection(cx);
        true
    }
    fn tab_owner(&self) -> Option<Entity<StartupView>> {
        self.tab_host.as_ref().and_then(WeakEntity::upgrade)
    }
    fn activate_tab(
        &mut self,
        next: Entity<Self>,
        close: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(root) = self.tab_owner() else { return };
        let current = cx.entity();
        if current == next || (!close && !self.can_park(window, cx)) {
            return;
        }
        self.tab_active = false;
        root.update(cx, |host, cx| {
            if close {
                host.tabs.retain(|editor| *editor != current)
            }
            if !host.tabs.contains(&next) {
                host.tabs.push(next.clone())
            }
            host.editor = Some(next.clone());
            cx.notify();
        });
        next.update(cx, |editor, cx| {
            editor.tab_active = true;
            editor.focus.focus(window, cx);
            cx.notify();
        });
    }
    // The active editor has already completed its save/discard decision.
    // Route Quit through each remaining editor's own guards, including
    // unfinished vector edits and asynchronous saves. Cancel stops the chain.
    pub(super) fn advance_close(
        &mut self,
        quit: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(root) = self.tab_owner() else {
            return false;
        };
        let tabs = &root.read(cx).tabs;
        let Some(index) = tabs.iter().position(|tab| *tab == cx.entity()) else {
            return false;
        };
        if tabs.len() < 2 {
            return false;
        }
        let next = tabs[if index > 0 { index - 1 } else { 1 }].clone();
        self.activate_tab(next.clone(), true, window, cx);
        if quit {
            next.update(cx, |editor, cx| editor.request(Pending::Quit, window, cx));
        }
        true
    }

    pub(super) fn tab_title(&self, index: usize) -> String {
        let title = self.document_title();
        if title == "Untitled" {
            format!("Untitled {}", index + 1)
        } else {
            title
        }
    }

    pub(super) fn active_tab_title(&self, cx: &Context<Self>) -> String {
        self.tab_owner()
            .and_then(|host| {
                host.read(cx)
                    .tabs
                    .iter()
                    .position(|tab| *tab == cx.entity())
            })
            .map_or_else(|| self.document_title(), |index| self.tab_title(index))
    }

    fn close_document_tab(
        &mut self,
        target: Entity<Self>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if target == cx.entity() {
            self.request(Pending::Close, window, cx);
            return;
        }
        let Some(host) = self.tab_owner() else { return };
        if !host.read(cx).tabs.contains(&target) || !self.can_park(window, cx) {
            return;
        }
        let other = target.read(cx);
        if !other.has_unsaved_work() && !other.create.saving && other.vector_draft.is_none() {
            other.recovery.clear();
            host.update(cx, |host, cx| {
                host.tabs.retain(|tab| *tab != target);
                cx.notify();
            });
            self.focus.focus(window, cx);
            cx.notify();
            return;
        }
        self.activate_tab(target.clone(), false, window, cx);
        // Closing this tab may immediately return focus to the editor whose
        // click handler is running. Wait until that borrow has been released.
        target.update(cx, |_, cx| {
            cx.defer_in(window, |editor, w, cx| {
                if editor.tab_active {
                    editor.request(Pending::Close, w, cx)
                }
            })
        });
    }

    pub(super) fn show_welcome(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        // Release the closed editor, its undo stack, watchers and recovery
        // instead of hiding the old document behind the welcome screen.
        let Some(host) = self.tab_owner() else { return };
        let doc = Document::new(1, 1);
        let pixels = image::RgbaImage::new(1, 1);
        let prepared = PreparedEditor {
            doc,
            project: None,
            path: None,
            status: String::new(),
            live_stamp: None,
            display: DisplaySurface::new(&pixels),
            pixels,
        };
        let next = cx.new(|cx| {
            let mut editor =
                EditorView::from_prepared(prepared, Some(host.downgrade()), false, window, cx);
            editor.welcome = true;
            editor
        });
        self.activate_tab(next, true, window, cx);
    }

    pub(super) fn welcome_body(&self, cx: &mut Context<Self>) -> Div {
        let t = cx.omarchy().clone();
        let mut actions = div()
            .w(px(344.))
            .flex()
            .flex_col()
            .gap_3()
            .child(
                gpui_kit::svg()
                    .path("studio-wordmark.svg")
                    .w(px(171.))
                    .h(px(32.))
                    .text_color(t.bright),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(t.secondary)
                    .mb_3()
                    .child("Start a new design or pick up where you left off."),
            );
        for (id, label, variant) in [
            ("new", "New document", ButtonVariant::Primary),
            ("open", "Open document…", ButtonVariant::Secondary),
            ("open-recent", "Recent projects", ButtonVariant::Outline),
            ("quit", "Quit Omuse", ButtonVariant::Outline),
        ] {
            let chord = self.shortcuts.chord(id);
            actions = actions.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        button(id, label, variant, cx)
                            .w(px(210.))
                            .debug_selector(move || format!("welcome-{id}").into())
                            .on_click(cx.listener(move |this, _, w, cx| this.command(id, w, cx))),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(t.secondary)
                            .child(shortcuts::display_chord(chord)),
                    ),
            );
        }
        div()
            .flex()
            .size_full()
            .items_center()
            .justify_center()
            .child(actions)
    }

    pub(super) fn welcome_view(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        window.set_window_title("Omuse");
        let t = cx.omarchy().clone();
        focus_scope("editor-root")
            .track_focus(&self.focus)
            .key_context("Omuse")
            .size_full()
            .bg(t.background)
            .text_color(t.foreground)
            .font_family(t.font)
            .on_action(cx.listener(|this, action: &Command, w, cx| {
                if matches!(
                    action.name.as_str(),
                    "new" | "open" | "open-recent" | "quit"
                ) {
                    this.command(&action.name, w, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &Quit, w, cx| this.command("quit", w, cx)))
            .child(self.welcome_body(cx))
            .into_any_element()
    }
    pub(super) fn open_tab(
        &mut self,
        path: Option<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(root) = self.tab_owner() else { return };
        if !self.can_park(window, cx) {
            return;
        }
        if let Some(path) = &path {
            let existing = root
                .read(cx)
                .tabs
                .iter()
                .find(|tab| {
                    if **tab == cx.entity() {
                        self.path.as_ref() == Some(path)
                    } else {
                        tab.read(cx).path.as_ref() == Some(path)
                    }
                })
                .cloned();
            if let Some(next) = existing {
                if next == cx.entity() {
                    self.focus.focus(window, cx);
                    cx.notify()
                } else {
                    self.activate_tab(next, false, window, cx)
                }
                return;
            }
        }
        if root.read(cx).tabs.len() >= 8 {
            self.status = "Close a tab before opening another (8 maximum)".into();
            self.focus.focus(window, cx);
            cx.notify();
            return;
        }
        let Some(cancel) = self.begin_photo_io(cx) else {
            return;
        };
        let identity = (
            self.dialog,
            self.dialog_generation,
            self.create.epoch,
            self.editor.revision(),
        );
        self.status = "Preparing new tab…".into();
        let fit = path.is_some();
        let guard = cancel.clone();
        let task = cx
            .background_executor()
            .spawn(async move { PreparedEditor::load(path, &guard) });
        cx.spawn_in(window, async move |view, cx| {
            let result = task.await;
            let _ = view.update_in(cx, |this, window, cx| {
                if !this.finish_photo_io(&cancel, identity) {
                    cx.notify();
                    return;
                }
                let Some(prepared) = result else { return };
                if fit && prepared.live_stamp.is_none() {
                    this.status = prepared.status;
                    this.focus.focus(window, cx);
                    cx.notify();
                    return;
                }
                if !this.tab_active || !this.can_park(window, cx) {
                    return;
                }
                let host = this.tab_host.clone();
                let next = cx.new(|cx| {
                    let mut editor = EditorView::from_prepared(prepared, host, false, window, cx);
                    editor.queue_initial_view(fit, window, cx);
                    editor
                });
                this.status = "Ready".into();
                this.activate_tab(next, false, window, cx);
            });
        })
        .detach();
        cx.notify()
    }
    pub(super) fn tab_strip(&self, cx: &mut Context<Self>) -> Option<Div> {
        let tabs = self.tab_owner()?.read(cx).tabs.clone();

        let t = cx.omarchy().clone();
        let mut row = div()
            .id("document-tabs")
            .flex()
            .flex_1()
            .min_w_0()
            .overflow_x_scroll()
            .gap_1();
        for (i, tab) in tabs.into_iter().enumerate() {
            let active = tab == cx.entity();
            let editor = if active { self } else { tab.read(cx) };
            let title = editor.tab_title(i);
            let dirty = if editor.has_unsaved_work() {
                "● "
            } else {
                ""
            };
            let target = tab.clone();
            row = row.child(
                div()
                    .flex()
                    .items_center()
                    .flex_shrink_0()
                    .rounded(control_radius())
                    .bg(if active {
                        t.selected_fill()
                    } else {
                        t.normal_fill()
                    })
                    .child(
                        div()
                            .id(("document-tab", i))
                            .max_w(px(185.))
                            .truncate()
                            .text_size(px(12.))
                            .px_3()
                            .py_1()
                            .rounded(control_radius())
                            .cursor_pointer()
                            .hover(|s| s.bg(t.hover_fill()))
                            .child(format!("{dirty}{title}"))
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.activate_tab(tab.clone(), false, w, cx)
                            })),
                    )
                    .child(
                        button(("tab-close", i), "×", ButtonVariant::Outline, cx)
                            .accessibility_label(format!("Close {title}"))
                            .debug_selector(move || format!("tab-close-{i}").into())
                            .disabled(self.busy || self.dialog != Dialog::None)
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.close_document_tab(target.clone(), w, cx)
                            })),
                    ),
            );
        }
        Some(
            div()
                .flex()
                .items_center()
                .flex_shrink_0()
                .px_2()
                .gap_1()
                .border_b_1()
                .border_color(t.divider())
                .child(row)
                .child(
                    button("tab-new", "+ New", ButtonVariant::Outline, cx)
                        .on_click(cx.listener(|this, _, w, cx| this.open_tab(None, w, cx))),
                ),
        )
    }
}
#[cfg(all(test, feature = "ui-test"))]
#[gpui_kit::test]
fn document_tabs_preserve_edits_guard_close_and_restore_focus(cx: &mut gpui_kit::TestAppContext) {
    cx.update(crate::init_test_theme);
    let (host, cx) = cx.add_window_view(|window, cx| StartupView::new(None, None, window, cx));
    for _ in 0..3 {
        cx.update(|w, cx| {
            w.draw(cx).clear(cx);
            w.simulate_next_frame(cx)
        });
        cx.run_until_parked();
    }
    cx.run_until_parked();
    cx.executor()
        .advance_clock(crate::startup::MAX_TRANSITION + std::time::Duration::from_millis(1));
    cx.run_until_parked();
    let first = cx.update(|_, cx| host.read(cx).editor_for_test().unwrap());
    cx.update(|w, cx| {
        first.update(cx, |this, cx| {
            this.dialog = Dialog::None;
            this.editor.add_layer("Original work");
            this.changed(cx);
            this.open_tab(None, w, cx);
        })
    });
    cx.run_until_parked();
    let second = cx.update(|_, cx| host.read(cx).editor_for_test().unwrap());
    assert_ne!(first, second);
    cx.update(|w, cx| {
        assert_eq!(host.read(cx).tabs.len(), 2);
        assert!(!second.read(cx).has_unsaved_work());
        assert_eq!(second.read(cx).dialog, Dialog::None);
        w.draw(cx).clear(cx);
        second.update(cx, |this, cx| {
            this.activate_tab(first.clone(), false, w, cx)
        });
        first.update(cx, |this, cx| {
            assert!(this.has_unsaved_work());
            this.request(Pending::Close, w, cx);
            assert_eq!(this.dialog, Dialog::Unsaved);
            this.perform(Pending::Close, w, cx);
        });
        assert_eq!(host.read(cx).tabs.len(), 1);
        assert!(second.read(cx).focus.is_focused(w));
    });
}

#[cfg(all(test, feature = "ui-test"))]
mod closing {
    use super::*;
    use gpui_kit::{Modifiers, TestAppContext, VisualTestContext};

    fn setup(cx: &mut TestAppContext) -> (Entity<StartupView>, &mut VisualTestContext) {
        cx.update(crate::init_test_theme);
        cx.update(|cx| install_shortcuts(&Shortcuts::default(), &Shortcuts::default(), cx));
        let (host, cx) = cx.add_window_view(|w, cx| StartupView::new(None, None, w, cx));
        cx.simulate_resize(gpui_kit::size(px(1440.), px(900.)));
        for _ in 0..3 {
            cx.update(|w, cx| {
                w.draw(cx).clear(cx);
                w.simulate_next_frame(cx)
            });
            cx.run_until_parked();
        }
        cx.executor()
            .advance_clock(crate::startup::MAX_TRANSITION + std::time::Duration::from_millis(1));
        cx.run_until_parked();
        active(&host, cx).update_in(cx, |v, w, cx| {
            v.dialog = Dialog::None;
            v.focus.focus(w, cx);
            cx.notify();
        });
        cx.run_until_parked();
        (host, cx)
    }
    fn active(host: &Entity<StartupView>, cx: &mut VisualTestContext) -> Entity<EditorView> {
        cx.update(|_, cx| host.read(cx).editor_for_test().unwrap())
    }
    fn click(cx: &mut VisualTestContext, selector: &'static str) {
        cx.update(|w, cx| w.draw(cx).clear(cx));
        let bounds = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("Missing {selector}"));
        cx.simulate_click(bounds.center(), Modifiers::default());
        cx.run_until_parked();
    }
    fn add(host: &Entity<StartupView>, cx: &mut VisualTestContext) -> Entity<EditorView> {
        active(host, cx).update_in(cx, |v, w, cx| v.open_tab(None, w, cx));
        cx.run_until_parked();
        active(host, cx)
    }

    #[gpui_kit::test]
    fn last_close_returns_to_welcome_and_can_create_or_open(cx: &mut TestAppContext) {
        let (host, cx) = setup(cx);
        let old = active(&host, cx);
        cx.simulate_keystrokes("ctrl-w");
        cx.run_until_parked();
        let home = active(&host, cx);
        assert_ne!(old, home);
        home.update(cx, |v, _| assert!(v.welcome));
        click(cx, "welcome-open");
        home.update(cx, |v, _| assert_eq!(v.dialog, Dialog::Open));
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        click(cx, "welcome-open-recent");
        home.update(cx, |v, _| assert_eq!(v.dialog, Dialog::Recent));
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        cx.simulate_keystrokes("ctrl-n");
        home.update_in(cx, |v, w, cx| {
            assert_eq!(v.dialog, Dialog::New);
            v.confirm_dialog(w, cx);
            assert!(!v.welcome);
            assert!(v.editor.document.width > 1);
        });
        cx.run_until_parked();
        click(cx, "tab-close-0");
        active(&host, cx).update(cx, |v, _| assert!(v.welcome));
    }

    #[gpui_kit::test]
    fn close_background_documents_targets_only_the_clicked_tab(cx: &mut TestAppContext) {
        let (host, cx) = setup(cx);
        let first = active(&host, cx);
        let middle = add(&host, cx);
        let last = add(&host, cx);
        click(cx, "tab-close-1");
        assert_eq!(active(&host, cx), last);
        cx.update(|_, cx| assert!(!host.read(cx).tabs.contains(&middle)));
        first.update(cx, |v, _| {
            v.editor.add_layer("Keep");
        });
        click(cx, "tab-close-0");
        assert_eq!(active(&host, cx), first);
        first.update(cx, |v, _| {
            assert!(matches!(v.pending, Some(Pending::Close)))
        });
        click(cx, "cancel-unsaved");
        first.update(cx, |v, _| assert!(v.has_unsaved_work()));
        cx.simulate_keystrokes("ctrl-w");
        click(cx, "discard");
        assert_eq!(active(&host, cx), last);
        cx.update(|_, cx| assert_eq!(host.read(cx).tabs.len(), 1));
    }

    #[gpui_kit::test]
    fn quit_checks_each_dirty_tab_and_cancel_stops_it(cx: &mut TestAppContext) {
        let (host, cx) = setup(cx);
        let first = active(&host, cx);
        first.update(cx, |v, _| {
            v.editor.add_layer("Keep");
        });
        let second = add(&host, cx);
        second.update(cx, |v, _| {
            v.editor.add_layer("Discard");
        });
        cx.simulate_keystrokes("ctrl-q");
        second.update(cx, |v, _| assert!(matches!(v.pending, Some(Pending::Quit))));
        click(cx, "discard");
        assert_eq!(active(&host, cx), first);
        first.update(cx, |v, _| assert!(matches!(v.pending, Some(Pending::Quit))));
        click(cx, "cancel-unsaved");
        first.update(cx, |v, _| {
            assert!(v.has_unsaved_work() && v.pending.is_none());
            assert_eq!(v.dialog, Dialog::None);
        });
    }
    #[gpui_kit::test]
    fn save_before_close_writes_the_project_and_cancellation_keeps_it_open(
        cx: &mut TestAppContext,
    ) {
        let (host, cx) = setup(cx);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("My drawing.omuse");
        let first = active(&host, cx);
        first.update(cx, |v, cx| {
            v.recovery = Recovery::at(dir.path().join("recovery"));
            v.editor = Editor::new(Document::new(36, 24));
            v.editor.add_layer("Illustration");
            v.changed(cx);
        });
        cx.simulate_keystrokes("ctrl-w");
        click(cx, "save-pending");
        first.update(cx, |v, _| assert_eq!(v.dialog, Dialog::Save));
        cx.simulate_keystrokes("escape");
        first.update(cx, |v, _| {
            assert!(v.pending.is_none() && v.has_unsaved_work())
        });
        cx.simulate_keystrokes("ctrl-w");
        click(cx, "save-pending");
        first.update_in(cx, |v, w, cx| {
            v.path_input.update(cx, |s, cx| {
                s.set_value(path.to_string_lossy().to_string(), w, cx)
            });
            v.confirm_dialog(w, cx);
        });
        cx.run_until_parked();
        let saved = document::open(&path).unwrap();
        assert_eq!(saved.layers[1].name, "Illustration");
        let home = active(&host, cx);
        home.update(cx, |v, _| assert!(v.welcome));
        cx.simulate_keystrokes("ctrl-o");
        home.update_in(cx, |v, w, cx| {
            assert_eq!(v.dialog, Dialog::Open);
            v.path_input.update(cx, |s, cx| {
                s.set_value(path.to_string_lossy().to_string(), w, cx)
            });
            v.confirm_dialog(w, cx);
        });
        cx.run_until_parked();
        home.update(cx, |v, _| {
            assert!(!v.welcome);
            assert_eq!(v.editor.document.layers[1].name, "Illustration");
        });
    }

    #[gpui_kit::test]
    fn quit_closes_the_window_with_multiple_clean_tabs(cx: &mut TestAppContext) {
        let (host, cx) = setup(cx);
        add(&host, cx);
        add(&host, cx);
        cx.update(|_, cx| assert_eq!(host.read(cx).tabs.len(), 3));
        cx.simulate_keystrokes("ctrl-q");
        cx.cx.update(|app| assert!(app.windows().is_empty()));
    }
    #[gpui_kit::test]
    fn close_from_artboards_returns_to_welcome(cx: &mut TestAppContext) {
        let (host, cx) = setup(cx);
        let view = active(&host, cx);
        view.update_in(cx, |v, w, cx| v.board_command("artboards", w, cx));
        cx.run_until_parked();
        view.update(cx, |v, _| assert!(v.boards.project.is_some()));
        cx.simulate_keystrokes("ctrl-w");
        active(&host, cx).update(cx, |v, _| assert!(v.welcome));
    }
}
