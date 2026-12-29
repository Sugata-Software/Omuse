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
    pub(super) fn close_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(root) = self.tab_owner() else {
            return false;
        };
        let tabs = &root.read(cx).tabs;
        if tabs.len() < 2 {
            return false;
        }
        let index = tabs.iter().position(|t| *t == cx.entity()).unwrap_or(0);
        let next = tabs[if index > 0 { index - 1 } else { 1 }].clone();
        self.activate_tab(next, true, window, cx);
        true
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
        if tabs.len() < 2 {
            return None;
        }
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
            let title = editor
                .path
                .as_ref()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| format!("Untitled {}", i + 1));
            let dirty = if editor.has_unsaved_work() {
                "● "
            } else {
                ""
            };
            row = row.child(
                div()
                    .id(("document-tab", i))
                    .flex_shrink_0()
                    .max_w(px(185.))
                    .truncate()
                    .text_size(px(12.))
                    .px_3()
                    .py_1()
                    .rounded(control_radius())
                    .cursor_pointer()
                    .bg(if active {
                        t.selected_fill()
                    } else {
                        t.normal_fill()
                    })
                    .hover(|s| s.bg(t.hover_fill()))
                    .child(format!("{dirty}{title}"))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.activate_tab(tab.clone(), false, window, cx)
                    })),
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
                )
                .child(
                    button("tab-close", "Close tab", ButtonVariant::Outline, cx)
                        .on_click(cx.listener(|this, _, w, cx| this.request(Pending::Quit, w, cx))),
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
            this.request(Pending::Quit, w, cx);
            assert_eq!(this.dialog, Dialog::Unsaved);
            this.perform(Pending::Quit, w, cx);
        });
        assert_eq!(host.read(cx).tabs.len(), 1);
        assert!(second.read(cx).focus.is_focused(w));
    });
}
