use ely_gpui_component::{
    fluent2 as f2,
    forms::InputEvent,
    primitives::FocusScope,
    theme::{ActiveTheme, Mode},
    typography::{Caption, Heading},
};
use gpui::{
    div, prelude::FluentBuilder, AppContext, Context, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Render, SharedString, StatefulInteractiveElement, Styled,
    Subscription, Window,
};

use crate::catalog::GROUPS;

pub struct Workbench {
    focus: FocusHandle,
    catalog: Entity<ComponentCatalog>,
    title: Entity<f2::Textarea>,
    notes: Entity<f2::Textarea>,
    active_nav: String,
    completed: bool,
    sync: bool,
    rating: u8,
    saved: bool,
}

impl Workbench {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let catalog = cx.new(|cx| ComponentCatalog::new(window, cx));
        let title = cx.new(|cx| {
            f2::Textarea::new(window, cx)
                .label("Task title")
                .placeholder("Task title")
        });
        let notes = cx.new(|cx| {
            f2::Textarea::new(window, cx)
                .label("Notes")
                .multi_line(2, 4)
                .placeholder("Add a short note")
        });
        Self {
            focus,
            catalog,
            title,
            notes,
            active_nav: "overview".to_string(),
            completed: false,
            sync: true,
            rating: 4,
            saved: false,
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
        let selected = id.to_string();
        let owner = cx.entity();
        f2::Nav::new(id, icon, label)
            .active(active)
            .on_click(move |_, cx| {
                owner.update(cx, |this, cx| {
                    this.active_nav = selected.clone();
                    cx.notify();
                });
            })
    }
}

struct ComponentCatalog {
    search: Entity<f2::Textarea>,
    _search_subscription: Subscription,
}

impl ComponentCatalog {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| {
            f2::Textarea::new(window, cx)
                .label("Search components")
                .placeholder("Search components")
        });
        let search_subscription = cx.subscribe(&search, |_, _, event: &InputEvent, cx| {
            if *event == InputEvent::Changed {
                cx.notify();
            }
        });
        Self {
            search,
            _search_subscription: search_subscription,
        }
    }

    fn group_cards(query: &str) -> impl IntoElement {
        let query = query.to_ascii_lowercase();
        let groups = GROUPS
            .iter()
            .filter_map(|(title, names)| {
                let matches: Vec<_> = names
                    .iter()
                    .copied()
                    .filter(|name| name.to_ascii_lowercase().contains(&query))
                    .collect();
                (!matches.is_empty()).then_some((*title, matches))
            })
            .collect::<Vec<_>>();

        div()
            .flex()
            .flex_wrap()
            .gap_3()
            .when(groups.is_empty(), |this| {
                this.child(f2::Text::new("No components match your search."))
            })
            .children(groups.into_iter().map(|(title, names)| {
                f2::Card::new()
                    .flex_1()
                    .min_w_64()
                    .header(f2::CardHeader::new(title))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_1p5()
                            .children(names.into_iter().map(f2::Badge::new)),
                    )
            }))
    }
}

impl Render for ComponentCatalog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.search.read(cx).text().trim().to_string();
        let search = f2::SearchBox::new("component-search", &self.search);
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(Heading::h2("Fluent 2 component groups"))
                    .child(search),
            )
            .child(Self::group_cards(&query))
    }
}

impl Render for Workbench {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let colors = &theme.colors;
        let next_mode = if theme.is_dark() {
            Mode::Light
        } else {
            Mode::Dark
        };
        let mode_label = if theme.is_dark() {
            "Light mode"
        } else {
            "Dark mode"
        };
        let completed = self.completed;
        let synced = self.sync;
        let rating = self.rating;
        let saved = self.saved;
        let task_title = self.title.clone();
        let task_notes = self.notes.clone();
        let owner = cx.entity();

        FocusScope::new(&self.focus)
            .root()
            .size_full()
            .flex()
            .flex_col()
            .bg(colors.bg)
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_4()
                    .px_5()
                    .py_2()
                    .border_b_1()
                    .border_color(colors.border)
                    .bg(colors.surface)
                    .child(f2::Breadcrumb::new(
                        "project-path",
                        [
                            f2::Crumb::new("projects", "Projects"),
                            f2::Crumb::new("fluent2", "Fluent 2 rollout"),
                        ],
                    ))
                    .child(
                        f2::Toolbar::new()
                            .child(f2::Button::new("theme-mode", mode_label).on_click(
                                move |_, _, cx| f2::FluentProvider::set_mode(next_mode, cx),
                            ))
                            .child(
                                f2::Button::new("new-task", "New task")
                                    .primary()
                                    .icon(f2::IconName::Plus)
                                    .on_click(move |_, _, cx| {
                                        task_title.update(cx, |input, cx| input.set_text("", cx));
                                        task_notes.update(cx, |input, cx| input.set_text("", cx));
                                        owner.update(cx, |this, cx| {
                                            this.completed = false;
                                            this.saved = false;
                                            cx.notify();
                                        });
                                    }),
                            ),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .child(self.sidebar(cx))
                    .child(self.content(completed, synced, rating, saved, cx)),
            )
    }
}

impl Workbench {
    fn sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let theme = cx.theme();
        let colors = &theme.colors;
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

    fn content(
        &self,
        completed: bool,
        synced: bool,
        rating: u8,
        saved: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let theme = cx.theme();
        let colors = &theme.colors;
        let muted = theme.colors.fg_muted;
        let owner = cx.entity();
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
        let owner_field = f2::Field::new("project-title", "Task title")
            .description("This title appears in the project list.")
            .child(f2::Input::new(&self.title));
        let notes_field =
            f2::Field::new("project-notes", "Notes").child(f2::Input::new(&self.notes));

        div()
            .id("fluent2-content")
            .flex_1()
            .min_w_0()
            .overflow_y_scroll()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_5()
                    .p_6()
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_start()
                            .justify_between()
                            .gap_4()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(Heading::h1("Fluent 2 rollout"))
                                    .child(f2::Text::new(
                                        "A project workspace built from Ely's GPUI component catalog.",
                                    )),
                            )
                            .child(
                                f2::AvatarGroup::new([
                                    f2::Avatar::new("team-maya", "Maya Chen"),
                                    f2::Avatar::new("team-lena", "Lena Ortiz"),
                                    f2::Avatar::new("team-eli", "Eli Morgan"),
                                    f2::Avatar::new("team-sam", "Sam Rivera"),
                                ]),
                            ),
                    )
                    .child(f2::MessageBar::new(
                        "catalog-note",
                        f2::Severity::Info,
                        "The Fluent 2 component catalog is grouped below, with GPUI counterparts listed in the example guide.",
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_3()
                            .child(
                                f2::Card::new()
                                    .flex_1()
                                    .min_w_48()
                                    .header(f2::CardHeader::new("Delivery"))
                                    .child(f2::ProgressBar::new("delivery-progress", 1.0))
                                    .child(Caption::new(format!(
                                        "{} components across {} groups",
                                        crate::catalog::component_count(),
                                        GROUPS.len()
                                    ))),
                            )
                            .child(
                                f2::Card::new()
                                    .flex_1()
                                    .min_w_48()
                                    .header(f2::CardHeader::new("Status"))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .child(f2::Badge::new("On track"))
                                            .child(f2::Tag::new("phase-tag", "Implementation")),
                                    )
                                    .child(Caption::new("Light and dark palettes")),
                            )
                            .child(
                                f2::Card::new()
                                    .flex_1()
                                    .min_w_48()
                                    .header(f2::CardHeader::new("Review team"))
                                    .child(f2::AvatarGroup::new([
                                        f2::Avatar::new("reviewer-a", "Ava Patel"),
                                        f2::Avatar::new("reviewer-b", "Noah Williams"),
                                        f2::Avatar::new("reviewer-c", "Mina Park"),
                                    ]))
                                    .child(Caption::new("3 reviewers assigned")),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_start()
                            .gap_3()
                            .child(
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
                                        .on_change({
                                            let owner = owner.clone();
                                            move |checked, _, cx| {
                                                owner.update(cx, |this, cx| {
                                                    this.completed = checked;
                                                    cx.notify();
                                                });
                                            }
                                        }),
                                    ),
                            )
                            .child(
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
                                                                this.sync = value;
                                                                cx.notify();
                                                            });
                                                        }
                                                    }),
                                            )
                                            .child(
                                                f2::Rating::new("project-rating", rating)
                                                    .max(5)
                                                    .on_change({
                                                        let owner = owner.clone();
                                                        move |value, _, cx| {
                                                            owner.update(cx, |this, cx| {
                                                                this.rating = value;
                                                                cx.notify();
                                                            });
                                                        }
                                                    }),
                                            )
                                            .child(
                                                f2::Button::new(
                                                    "save-task",
                                                    if saved { "Saved" } else { "Save task" },
                                                )
                                                    .primary()
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.saved = true;
                                                        cx.notify();
                                                    })),
                                            ),
                                    ),
                            ),
                    )
                    .child(self.catalog.clone())
                    .child(
                        f2::Card::new()
                            .header(f2::CardHeader::new("More patterns"))
                            .child(
                                f2::Accordion::new("example-accordion")
                                    .first_open()
                                    .item(
                                        f2::AccordionItem::new("Keyboard access")
                                            .child(f2::Text::new(
                                                "Buttons, navigation and fields remain in the normal keyboard sequence.",
                                            )),
                                    )
                                    .item(
                                        f2::AccordionItem::new("Theme modes")
                                            .child(f2::Text::new(
                                                "Use the mode control in the toolbar to inspect light and dark tokens.",
                                            )),
                                    ),
                            ),
                    )
                    .child(
                        f2::Toolbar::new()
                            .border_t_1()
                            .border_color(colors.border)
                            .child(Caption::new(format!(
                                "{} Fluent 2 components · Ely GPUI",
                                crate::catalog::component_count()
                            )))
                            .child(div().flex_1())
                            .child(f2::Badge::new("Ready")),
                    )
                    .child(
                        f2::Text::new(SharedString::from(format!(
                            "Use the README crosswalk to find the native Ely API for each of the {} catalog entries.",
                            crate::catalog::component_count()
                        )))
                        .text_color(muted),
                    ),
            )
    }
}
