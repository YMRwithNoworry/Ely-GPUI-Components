use ely_gpui_component::{
    fluent2 as f2,
    forms::InputEvent,
    primitives::FocusScope,
    theme::{ActiveTheme, Mode},
    typography::{Caption, Heading},
};
use gpui::{
    AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    Render, SharedString, StatefulInteractiveElement, Styled, Subscription, Window, div,
    prelude::FluentBuilder,
};

use crate::{
    catalog::GROUPS,
    panels::{Sidebar, TaskDetails, TaskList},
};

pub struct Workbench {
    focus: FocusHandle,
    catalog: Entity<ComponentCatalog>,
    sidebar: Entity<Sidebar>,
    task_list: Entity<TaskList>,
    task_details: Entity<TaskDetails>,
    title: Entity<f2::Textarea>,
    notes: Entity<f2::Textarea>,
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
        let sidebar = cx.new(|_| Sidebar::new());
        let task_list = cx.new(|_| TaskList::new());
        let task_details = cx.new(|_| TaskDetails::new(title.clone(), notes.clone()));
        Self {
            focus,
            catalog,
            sidebar,
            task_list,
            task_details,
            title,
            notes,
        }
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
        let task_title = self.title.clone();
        let task_notes = self.notes.clone();
        let task_list = self.task_list.clone();
        let task_details = self.task_details.clone();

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
                                        task_list.update(cx, |list, cx| list.reset(cx));
                                        task_details.update(cx, |details, cx| details.reset(cx));
                                    }),
                            ),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .child(self.sidebar.clone())
                    .child(self.content(cx)),
            )
    }
}

impl Workbench {
    fn task_panels(&self) -> impl IntoElement + use<> {
        div()
            .flex()
            .flex_wrap()
            .items_start()
            .gap_3()
            .child(self.task_list.clone())
            .child(self.task_details.clone())
    }

    fn content(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let theme = cx.theme();
        let colors = &theme.colors;
        let muted = theme.colors.fg_muted;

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
                    .child(self.task_panels())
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
