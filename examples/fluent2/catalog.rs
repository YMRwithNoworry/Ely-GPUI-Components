pub const GROUPS: [(&str, &[&str]); 7] = [
    (
        "Foundations",
        &[
            "FluentProvider",
            "Icon",
            "Image",
            "Label",
            "Link",
            "Text",
            "Tooltip",
            "Divider",
        ],
    ),
    ("Actions", &["Button", "Dropdown", "Menu", "Toolbar"]),
    (
        "Navigation",
        &["Breadcrumb", "Nav", "TabList", "List", "Tree"],
    ),
    (
        "Forms",
        &[
            "Field",
            "InfoLabel",
            "Input",
            "Textarea",
            "SearchBox",
            "Combobox",
            "Checkbox",
            "RadioGroup",
            "Select",
            "Slider",
            "SpinButton",
            "Switch",
            "TagPicker",
        ],
    ),
    (
        "Content",
        &[
            "Avatar",
            "AvatarGroup",
            "Badge",
            "Card",
            "Carousel",
            "Persona",
            "Tag",
        ],
    ),
    (
        "Feedback",
        &[
            "MessageBar",
            "ProgressBar",
            "Rating",
            "Skeleton",
            "Spinner",
            "Toast",
        ],
    ),
    ("Overlays", &["Accordion", "Dialog", "Drawer", "Popover"]),
];

pub fn component_count() -> usize {
    GROUPS.iter().map(|(_, names)| names.len()).sum()
}
