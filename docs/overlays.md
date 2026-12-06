# Overlays

Display dialogs, confirmation alert dialogs, popovers, drawers, side sheets, and CSS-only tooltips without inline JavaScript event handlers.

All interactive overlays (`dialog`, `alert-dialog`, `popover`, `drawer`, `sheet`) require an explicit, valid `id` prop. Dialog open, close, and backdrop-click actions use `data-bc-*` attributes handled by `oxblade-basecoat.min.js` so strict CSP works without `'unsafe-inline'`.

## Dialog (`<x-basecoat::dialog>`)

Matches Basecoat's `dialog` macro structure. Requires `id`.

- Props: `id` *(required)*, `trigger`, `title`, `description`, `footer`, `open: bool`, `close_button: bool` (default `true`), `close_on_overlay_click: bool` (default `true`), `dialog_attrs`, `trigger_attrs`, `header_attrs`, `body_attrs`, `footer_attrs`.
- Slots: `<x-slot:trigger>`, `<x-slot:header>`, `<x-slot:title>`, `<x-slot:description>`, default slot for body `<section>`, `<x-slot:footer>`.
- Open any dialog from another button by adding `data-bc-dialog-open="<id>"`, and close it from inside with `data-bc-dialog-close="true"`.

```blade
<x-basecoat::dialog id="edit-profile" trigger="Edit profile" title="Edit profile" description="Update your display name.">
    <x-basecoat::field id="display-name" label="Display name">
        <x-basecoat::input id="display-name" name="name" value="Jane Van Placeholder" />
    </x-basecoat::field>
    <x-slot:footer>
        <x-basecoat::button variant="outline" data-bc-dialog-close="true">Cancel</x-basecoat::button>
        <x-basecoat::button type="submit">Save</x-basecoat::button>
    </x-slot:footer>
</x-basecoat::dialog>
```

## Alert dialog (`<x-basecoat::alert-dialog>`)

Renders `<dialog class="dialog" role="alertdialog">` wired to `aria-labelledby` and `aria-describedby`. Unlike `<x-basecoat::dialog>`, it disables backdrop dismissal and omits the top-right close button so users make an explicit choice.

```blade
<x-basecoat::alert-dialog id="confirm-delete" trigger="Delete workspace" title="Delete workspace?" description="This removes all projects permanently.">
    <x-slot:footer>
        <x-basecoat::button variant="outline" data-bc-dialog-close="true">Cancel</x-basecoat::button>
        <x-basecoat::button variant="destructive">Delete</x-basecoat::button>
    </x-slot:footer>
</x-basecoat::alert-dialog>
```

## Popover (`<x-basecoat::popover>`)

Matches Basecoat's `popover` macro and `popover.min.js`. Requires `id`.

- Props: `id` *(required)*, `trigger` (or `<x-slot:trigger>`), `side` (`top`, `bottom`, `left`, `right`), `align` (`start`, `center`, `end`), `main_attrs`, `trigger_attrs`, `popover_attrs`.

```blade
<x-basecoat::popover id="column-picker" trigger="Columns" side="bottom" align="end">
    <x-basecoat::checkbox name="cols[]" value="owner" label="Owner" checked />
</x-basecoat::popover>
```

## Drawer and sheet (`<x-basecoat::drawer>`, `<x-basecoat::sheet>`)

Both use Basecoat's `drawer.min.js` controller and CSP-safe `data-bc-*` open/close hooks. Both require `id`.

- `<x-basecoat::drawer>`: defaults to `side="bottom"` (`bottom`, `top`, `left`, `right`).
- `<x-basecoat::sheet>`: side panel defaulting to `side="right"` (`right`, `left`, `top`, `bottom`), suited to table filter drawers and quick-create forms.
- Props: `id` *(required)*, `trigger`, `title`, `description`, `side`, `open: bool`, `close_button: bool` (sheet, default `true`), `close_on_overlay_click: bool` (default `true`), `dialog_attrs`, `trigger_attrs`.

```blade
<x-basecoat::sheet id="table-filters" trigger="Filters" title="Filter contacts" side="right">
    <p>Filter controls go here.</p>
</x-basecoat::sheet>
```

## Tooltip (`<x-basecoat::tooltip>`)

Basecoat tooltips are CSS-only and single-line plain text.

- Props: `text` *(required, escaped)*, `side` (`top`, `bottom`, `left`, `right`, `inline-start`, `inline-end`), `align` (`start`, `center`, `end`), `tag` (default `"span"`).

```blade
<x-basecoat::tooltip text="Copy invoice URL" side="top">
    <x-basecoat::button variant="outline" size="icon" aria-label="Copy invoice URL">
        <x-lucide-copy class="size-4" aria-hidden="true" />
    </x-basecoat::button>
</x-basecoat::tooltip>
```
