# Fluent 2 example

Run the desktop sample from the repository root:

```powershell
cargo run --example fluent2
```

The release build shows GPUI frame-duration statistics with this feature:

```powershell
cargo run --release --example fluent2 --features performance-profiling
```

It opens a project workspace with the Fluent 2 light and dark brand palettes, interactive task controls, and all 47 entries from the Fluent 2 React overview arranged into functional groups. The catalog uses Ely's existing GPUI implementations through `ely_gpui_component::fluent2`.

| Fluent 2 component | Ely GPUI counterpart |
| --- | --- |
| Accordion | `layout::Accordion` |
| Avatar | `data_display::Avatar` |
| AvatarGroup | `data_display::AvatarGroup` |
| Badge | `data_display::Badge` |
| Breadcrumb | `navigation::Breadcrumb` |
| Button | `buttons::Button` |
| Card | `layout::Card` |
| Carousel | `data_display::Carousel` |
| Checkbox | `forms::Checkbox` |
| Combobox | `forms::Combobox` |
| Dialog | `overlays::Dialog` |
| Divider | `primitives::Divider` |
| Drawer | `layout::Drawer` |
| Dropdown | `forms::Select` |
| Field | `forms::FormField` |
| FluentProvider | `fluent2::FluentProvider` |
| Icon | `primitives::Icon` |
| Image | `primitives::Image` |
| InfoLabel | `forms::FormLabel` with `.help(...)` |
| Input | `forms::Input` with `forms::TextInput` state |
| Label | `typography::Label` |
| Link | `fluent2::Link` or `fluent2::ExternalLink` |
| List | `lists::List` and `lists::ListItem` |
| Menu | `menus::Menu` and `menus::DropdownMenu` |
| MessageBar | `feedback::Banner` or `feedback::InlineMessage` |
| Nav | `navigation::NavItem` and `navigation::NavGroup` |
| Persona | `data_display::UserChip` |
| Popover | `overlays::Popover` |
| ProgressBar | `motion::ProgressBar` |
| RadioGroup | `forms::RadioGroup` |
| Rating | `forms::Rating` |
| SearchBox | `forms::SearchInput` |
| Select | `forms::ListBox` |
| Skeleton | `motion::Skeleton` |
| Slider | `forms::Slider` |
| SpinButton | `forms::NumberInput` |
| Spinner | `motion::Spinner` |
| Switch | `forms::Switch` |
| TabList | `navigation::Tabs` |
| Tag | `data_display::Tag` |
| TagPicker | `forms::TagInput` |
| Text | `typography::Paragraph` |
| Textarea | `forms::TextInput::multi_line(...)` |
| Toast | `feedback::Toast`, `feedback::Toaster`, and `feedback::ToastViewport` |
| Toolbar | `shell::Toolbar` |
| Tooltip | `primitives::Tooltip` and `primitives::TooltipTrigger` |
| Tree | `lists::Tree` and `lists::TreeNode` |

The Fluent 2 names provide a discovery namespace. Stateful and composite APIs retain their native Ely constructors and GPUI ownership model.
