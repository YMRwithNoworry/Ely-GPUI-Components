use ely_gpui_component::{fluent2 as f2, theme::ActiveTheme, typography::Heading};
use gpui::{Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div};

pub struct Sidebar {
    active_nav: &'static str,
}

impl Sidebar {
    pub fn new() -> Self {
        Self {
            active_nav: "overview",
        }
    }

    fn nav(
        &self,
        id: &'static str,
        icon: f2::IconName,
        label: &'static str,
        cx: &mut Context<Self>,
    ) -> f2::Nav {
        let active = self.active_nav == id;
        let owner = cx.entity();
        f2::Nav::new(id, icon, label)
            .active(active)
            .on_click(move |_, cx| {
                owner.update(cx, |this, cx| {
                    if this.active_nav != id {
                        this.active_nav = id;
                        cx.notify();
                    }
                });
            })
    }
}

impl Render for Sidebar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = &cx.theme().colors;
        div()
            .flex_none()
            .w_56()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .border_r_1()
            .border_color(colors.border)
            .bg(colors.surface)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .py_3()
                    .child(f2::Icon::new(f2::IconName::Box))
                    .child(Heading::h4("Northstar Studio")),
            )
            .child(self.nav("overview", f2::IconName::Inbox, "Overview", cx))
            .child(self.nav("tasks", f2::IconName::Check, "My tasks", cx))
            .child(self.nav("people", f2::IconName::Users, "People", cx))
            .child(self.nav("components", f2::IconName::Layers, "Components", cx))
            .child(self.nav("settings", f2::IconName::Settings, "Settings", cx))
            .child(div().flex_1())
            .child(f2::Persona::new("profile-maya", "Maya Chen"))
    }
}

pub struct TaskList {
    completed: bool,
}

impl TaskList {
    pub fn new() -> Self {
        Self { completed: false }
    }

    pub fn reset(&mut self, cx: &mut Context<Self>) {
        if self.completed {
            self.completed = false;
            cx.notify();
        }
    }
}

impl Render for TaskList {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let owner = cx.entity();
        let completed = self.completed;
        let tasks = f2::List::new()
            .divided()
            .child(
                f2::ListItem::new("task-tokens", "Align the color tokens")
                    .description("Fluent neutral and brand roles")
                    .leading(f2::Avatar::new("owner-lena", "Lena Ortiz"))
                    .trailing(f2::Badge::new("In progress")),
            )
            .child(
                f2::ListItem::new("task-fields", "Review form fields")
                    .description("Input, validation and helper text")
                    .leading(f2::Avatar::new("owner-eli", "Eli Morgan"))
                    .trailing(f2::Badge::new("Today")),
            )
            .child(
                f2::ListItem::new("task-overlays", "Check overlay focus")
                    .description("Dialog, popover and drawer flows")
                    .leading(f2::Avatar::new("owner-sam", "Sam Rivera"))
                    .trailing(f2::Badge::new("Next")),
            );

        f2::Card::new()
            .flex_1()
            .min_w_80()
            .header(f2::CardHeader::new("Upcoming work"))
            .child(tasks)
            .child(
                f2::Checkbox::new(
                    "task-review",
                    if completed {
                        f2::CheckState::On
                    } else {
                        f2::CheckState::Off
                    },
                )
                .label("Review handoff")
                .on_change(move |checked, _, cx| {
                    owner.update(cx, |this, cx| {
                        if this.completed != checked {
                            this.completed = checked;
                            cx.notify();
                        }
                    });
                }),
            )
    }
}

pub struct TaskDetails {
    title: Entity<f2::Textarea>,
    notes: Entity<f2::Textarea>,
    sync: bool,
    rating: u8,
    saved: bool,
}

impl TaskDetails {
    pub fn new(title: Entity<f2::Textarea>, notes: Entity<f2::Textarea>) -> Self {
        Self {
            title,
            notes,
            sync: true,
            rating: 4,
            saved: false,
        }
    }

    pub fn reset(&mut self, cx: &mut Context<Self>) {
        let changed = self.saved;
        self.saved = false;
        if changed {
            cx.notify();
        }
    }
}

impl Render for TaskDetails {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let owner = cx.entity();
        let synced = self.sync;
        let rating = self.rating;
        let saved = self.saved;
        let owner_field = f2::Field::new("project-title", "Task title")
            .description("This title appears in the project list.")
            .child(f2::Input::new(&self.title));
        let notes_field =
            f2::Field::new("project-notes", "Notes").child(f2::Input::new(&self.notes));

        f2::Card::new()
            .flex_1()
            .min_w_64()
            .header(f2::CardHeader::new("Task details"))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(owner_field)
                    .child(notes_field)
                    .child(
                        f2::Switch::new("sync-setting", synced)
                            .label("Sync changes")
                            .on_change({
                                let owner = owner.clone();
                                move |value, _, cx| {
                                    owner.update(cx, |this, cx| {
                                        if this.sync != value {
                                            this.sync = value;
                                            cx.notify();
                                        }
                                    });
                                }
                            }),
                    )
                    .child(f2::Rating::new("project-rating", rating).max(5).on_change({
                        let owner = owner.clone();
                        move |value, _, cx| {
                            owner.update(cx, |this, cx| {
                                if this.rating != value {
                                    this.rating = value;
                                    cx.notify();
                                }
                            });
                        }
                    }))
                    .child(
                        f2::Button::new("save-task", if saved { "Saved" } else { "Save task" })
                            .primary()
                            .on_click(cx.listener(|this, _, _, cx| {
                                if !this.saved {
                                    this.saved = true;
                                    cx.notify();
                                }
                            })),
                    ),
            )
    }
}
