# Feedback

Communicate status and progress using Basecoat alerts, badges, toasts, progress bars, skeletons, spinners, empty states, and status markers.

## Alert (`<x-basecoat::alert>`)

Renders `<div class="alert">` with `role="status"` by default, or `role="alert"` and `data-variant="destructive"` when `variant="destructive"`.

- Props: `variant` (`default` or `destructive`), `title`, `description`.
- Slots: `<x-slot:icon>`, `<x-slot:title>`, default slot (overrides `description` when non-empty).

```blade
<x-basecoat::alert variant="destructive" title="Payment failed">
    Check your card expiry date and try again.
</x-basecoat::alert>
```

## Badge (`<x-basecoat::badge>`)

Renders `<span class="badge">` or `<a href="..." class="badge">` when `href` is set.

- Props: `variant` (`primary`, `secondary`, `outline`, `destructive`), `href` (validated).

```blade
<x-basecoat::badge variant="secondary">In review</x-basecoat::badge>
<x-basecoat::badge variant="outline" href="/releases/0-1">v0.1.0</x-basecoat::badge>
```

## Toast and toaster (`<x-basecoat::toaster>`, `<x-basecoat::toast>`)

Matches Basecoat's `toaster` and `toast` macros (`toast.min.js`).

- `<x-basecoat::toaster>`: defaults to `id="toaster"` (page singleton expected by Basecoat's JS runtime); accepts `align` (`start`, `center`, `end`), `:toasts`, `attrs`, and default slot for `<x-basecoat::toast>` children.
- `<x-basecoat::toast>`: `category` (`success`, `error`, `info`, `warning`, `loading`; default `"success"`), `title`, `description`, `action` (`{ label, href? }`), `cancel` (`{ label, href? }`), `duration` (ms), `close_button: Option<bool>` (default `true`), `attrs`.
- Error toasts use `role="alert"`; other categories use `role="status"` with `aria-atomic="true"`.
- For security, `action.onclick` and `cancel.onclick` keys inside structured data maps are ignored and never emitted; use `href` (validated) or custom slots `<x-slot:action>` / `<x-slot:cancel>`.

```blade
<x-basecoat::toaster align="end">
    <x-basecoat::toast category="success" title="Saved" description="Account settings updated." />
</x-basecoat::toaster>
```

## Progress, skeleton, spinner, empty state, and marker

| Component | Root element | Props |
| --- | --- | --- |
| `<x-basecoat::progress>` | `<div class="progress" role="progressbar">` | `value: f64`, `min` (default `0`), `max` (default `100`), `label` (`aria-label`) |
| `<x-basecoat::skeleton>` | `<div class="skeleton" aria-hidden="true">` | pass width/height classes (`class="h-4 w-48"`) |
| `<x-basecoat::spinner>` | `<svg role="status" class="animate-spin">` | `label` (default `"Loading"`) |
| `<x-basecoat::empty>` | `<section class="empty">` | `title`, `description`, slots `<x-slot:icon>` / `<x-slot:media>`, default slot for actions |
| `<x-basecoat::marker>` | `<div class="marker" role="status">` | `label`, `variant` |

```blade
<x-basecoat::progress :value="72" label="Import progress" />
<x-basecoat::skeleton class="h-4 w-56" />
<x-basecoat::spinner label="Loading records" class="size-5" />
<x-basecoat::empty title="No invoices yet" description="Create your first invoice to bill a customer.">
    <x-basecoat::button href="/invoices/new">New invoice</x-basecoat::button>
</x-basecoat::empty>
```
