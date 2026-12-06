# Actions

Use Basecoat buttons, button groups, pressable toggles, toggle groups, and the dark-mode theme switcher with Blade attribute merging and CSP-safe hooks.

## Button (`<x-basecoat::button>`)

Renders `<button type="button" class="btn">` by default, or `<a href="..." class="btn">` when you pass `href`.

| Prop | Values | Default |
| --- | --- | --- |
| `variant` | `primary`, `secondary`, `outline`, `ghost`, `link`, `destructive` | omitted (primary) |
| `size` | `xs`, `sm`, `default`, `lg`, `icon`, `icon-xs`, `icon-sm`, `icon-lg`, `sm-icon`, `lg-icon` | omitted |
| `href` | Validated relative or `http`/`https`/`mailto`/`tel` URL | `None` |

Named slots: `<x-slot:icon>` renders before the default slot.

```blade
<x-basecoat::button type="submit">Save changes</x-basecoat::button>
<x-basecoat::button variant="outline" size="sm" href="/settings">
    <x-slot:icon><x-lucide-settings class="size-4" aria-hidden="true" /></x-slot:icon>
    Settings
</x-basecoat::button>
<x-basecoat::button variant="destructive" size="icon" aria-label="Delete item">
    <x-lucide-trash-2 class="size-4" aria-hidden="true" />
</x-basecoat::button>
```

Invalid `variant`, `size`, or unsafe `href` values (such as `javascript:`) return `oxblade::error::ErrorKind::Render`. Legacy aliases `sm-icon` and `lg-icon` normalize to Basecoat v1.3.0's `data-size="icon-sm"` and `data-size="icon-lg"`.

## Button group (`<x-basecoat::button-group>`)

Renders `<div role="group" class="button-group">`.

- `orientation`: `horizontal` or `vertical` (sets `data-orientation`).

```blade
<x-basecoat::button-group aria-label="Formatting actions">
    <x-basecoat::button variant="outline">Bold</x-basecoat::button>
    <x-basecoat::button variant="outline">Italic</x-basecoat::button>
</x-basecoat::button-group>
```

## Toggle (`<x-basecoat::toggle>`)

Renders `<button type="button" class="btn" aria-pressed="true|false">`.

- `pressed`: boolean (`false` by default).
- `variant`: `ghost` (default) or `outline`.
- `size`: `sm`, `lg`, `icon`, `icon-sm`, `icon-lg`.

```blade
<x-basecoat::toggle :pressed="is_pinned" variant="outline" size="sm">
    Pin thread
</x-basecoat::toggle>
```

## Toggle group (`<x-basecoat::toggle-group>`)

Renders `<fieldset class="button-group" role="group">`.

- `variant`: `ghost` or `outline`.
- `size`: `xs`, `sm`, `default`, `lg`, `icon`, `icon-xs`, `icon-sm`, `icon-lg`.
- `orientation`: `horizontal` or `vertical`.

```blade
<x-basecoat::toggle-group variant="outline" aria-label="Text alignment">
    <x-basecoat::toggle :pressed="true">Left</x-basecoat::toggle>
    <x-basecoat::toggle>Center</x-basecoat::toggle>
    <x-basecoat::toggle>Right</x-basecoat::toggle>
</x-basecoat::toggle-group>
```

## Theme switcher (`<x-basecoat::theme-switcher>`)

Renders an accessible icon button with `data-bc-theme-toggle` (handled by `oxblade-basecoat.min.js` without inline `onclick`) and sun/moon icons that switch with `html.dark`.

- `label`: accessible label and tooltip text (default `"Toggle dark mode"`).
- `side`: tooltip side (`top`, `right`, `bottom`, `left`; default `"bottom"`).
- Slots: `<x-slot:light>` and `<x-slot:dark>` override the built-in sun and moon SVGs.

```blade
<x-basecoat::theme-switcher label="Switch color theme" side="bottom" />
```

See [Assets and theming](assets-and-theming.md#dark-mode) for the opt-in `<x-basecoat::theme-script />` head helper.
