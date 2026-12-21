//! Arrange New Tab, favorites, recent files and launcher shortcuts.
use tenko_workspace_sdk::{export_workspace, EditorView, Kind, LaunchAction, Launcher, Part};

/// Customize this function to change the launcher. Tenko supplies no file
/// list, query or account information when asking for the start screen.
fn launcher(first: &str, count: u32) -> Launcher {
    use LaunchAction::{Create, Open, Plugin};
    let actions = match first {
        "open" => [Open, Create, Plugin],
        "plugin" => [Plugin, Open, Create],
        _ => [Create, Open, Plugin],
    };
    Launcher { actions, count }
}

// New Tab (`library`). Tenko lists every favorite and recent file, runs every
// action and keeps your history private. These tables only arrange them.
// `parts`, in display order: "heading" (Kind::Summary, the title and
// subtitle), then "favorites" and "recent" (Kind::Records, the two file
// lists). "recent" is required. Leaving out "favorites" hides it and its
// splitter, and the first list is the splitter's primary.
// `columns`: the details after each name, as (field, header): "type", "size"
// and "modified", each at most once. A header has up to 36 characters and
// starts with a letter or digit.
// `tools`: the actions in order, as tenko_workspace_sdk::Slot(action,
// caption, ""). "create" and "open" are required once any is listed, "plugin"
// is optional, and an action left out follows the launcher's order (First
// action on New Tab). A caption adds to the action's tooltip. These actions
// take no icon. Empty `tools` keeps the launcher's order.

// Tenko's own New Tab: the heading, Favorite files then Recent files, and
// Type, Size and Modified after each name.
const LIBRARY: EditorView = EditorView {
    compact: false,
    tools: &[],
    columns: &[("type", "Type"), ("size", "Size"), ("modified", "Modified")],
    parts: &[Part::of("heading", Kind::Summary), Part::of("favorites", Kind::Records), Part::of("recent", Kind::Records)],
};

// Recent files first, without the heading, with the date before the format.
const LIBRARY_RECENT_FIRST: EditorView = EditorView {
    compact: false,
    tools: &[],
    columns: &[("modified", "Modified"), ("type", "Type")],
    parts: &[Part::of("recent", Kind::Records), Part::of("favorites", Kind::Records)],
};

// Open Recent File (`recent-menu`), the jump menu. One "recent" part
// (Kind::Records). `groups` may hold one level: "day" (Today, Yesterday,
// Last seven days, Earlier; each day's files newest first) or "kind" (formats
// A to Z; files in Tenko's recent order). No level lists the files A to Z.
// Typing searches every file. `columns` holds at most one detail, each file's
// second line: "location" (its path), "kind" (its format) or "opened" (when
// you last opened it). No detail leaves one line. The menu has no `tools`.

// Tenko's own menu: one list, each file's path on its second line.
const MENU: EditorView = EditorView {
    compact: false,
    tools: &[],
    columns: &[("location", "Location")],
    parts: &[Part::of("recent", Kind::Records)],
};

// Files under the day you last opened them, each with its time.
const MENU_RECENT_FIRST: EditorView = EditorView {
    compact: false,
    tools: &[],
    columns: &[("opened", "Opened")],
    parts: &[Part { groups: &["day"], ..Part::of("recent", Kind::Records) }],
};

/// Customize this function to arrange New Tab ("library") and the Open
/// Recent File menu ("recent-menu"). Tenko sends only the `editor-view`
/// choice. Keep "standard" as Tenko's own layout. `None` keeps Tenko's editor.
fn editor_view(editor: &str, choice: &str) -> Option<&'static EditorView> {
    match (editor, choice) {
        ("library", "recent-first") => Some(&LIBRARY_RECENT_FIRST),
        ("library", _) => Some(&LIBRARY),
        ("recent-menu", "recent-first") => Some(&MENU_RECENT_FIRST),
        ("recent-menu", _) => Some(&MENU),
        _ => None,
    }
}

export_workspace!(view = editor_view, launcher = launcher);
