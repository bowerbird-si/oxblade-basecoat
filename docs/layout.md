# Layout

Arrange content into Basecoat cards, accordions, collapsibles, separators, scroll areas, aspect-ratio frames, text-direction wrappers, and list items.

## Card (`<x-basecoat::card>`)

Renders `<div class="card">`. Use quick props (`title`, `description`, `<x-slot:header>`, `<x-slot:footer>`) or compose with `<x-basecoat::card.header>`, `<x-basecoat::card.content>`, and `<x-basecoat::card.footer>`.

```blade
<x-basecoat::card title="Billing summary" description="Current plan and next invoice date.">
    <p>Pro plan — $29/month</p>
    <x-slot:footer>
        <x-basecoat::button variant="outline">Manage plan</x-basecoat::button>
    </x-slot:footer>
</x-basecoat::card>

<x-basecoat::card>
    <x-basecoat::card.header title="Team members" description="Active seats in this workspace." />
    <x-basecoat::card.content>
        <p>12 members</p>
    </x-basecoat::card.content>
    <x-basecoat::card.footer>
        <x-basecoat::button size="sm">Invite member</x-basecoat::button>
    </x-basecoat::card.footer>
</x-basecoat::card>
```

Set `raw` (`:raw="true"`) when passing arbitrary custom children directly inside `<div class="card">` without automatic `<section>` wrapping.

## Accordion (`<x-basecoat::accordion>`, `<x-basecoat::accordion.item>`)

Uses native `<details>` and `<summary>` elements inside `<section class="accordion">`. Basecoat's `accordion.min.js` closes sibling items unless `multiple` is set.

- `<x-basecoat::accordion>`: `multiple: bool`.
- `<x-basecoat::accordion.item>`: `title`, `open: bool`, `disabled: bool`, `<x-slot:title>`, default slot.

```blade
<x-basecoat::accordion>
    <x-basecoat::accordion.item title="How are seats billed?" :open="true">
        <p>Seats are prorated daily on your monthly invoice.</p>
    </x-basecoat::accordion.item>
    <x-basecoat::accordion.item title="Can I export my data?">
        <p>Export CSV or JSON archives from Workspace Settings at any time.</p>
    </x-basecoat::accordion.item>
</x-basecoat::accordion>
```

## Collapsible (`<x-basecoat::collapsible>`)

Renders a standalone native `<details>` / `<summary>` disclosure with `title` (or `<x-slot:trigger>`) and `open: bool`.

```blade
<x-basecoat::collapsible title="Advanced headers">
    <p>Custom HTTP headers sent on webhook deliveries.</p>
</x-basecoat::collapsible>
```

## Separator, scroll area, aspect ratio, direction, and item

| Component | Root element | Props |
| --- | --- | --- |
| `<x-basecoat::separator>` | `<hr role="separator">` | `orientation` (`horizontal`, `vertical`), `decorative: bool` |
| `<x-basecoat::scroll-area>` | `<div class="scrollbar" role="region" tabindex="0">` | `label` (`aria-label`) |
| `<x-basecoat::aspect-ratio>` | `<div>` | `ratio` (`video`, `square`, numeric or `W / H` ratio) |
| `<x-basecoat::direction>` | `<div dir="rtl">` | `dir` (`rtl`, `ltr`, `auto`; default `rtl`), `lang` |
| `<x-basecoat::item>` | `<article class="item">` | `variant` (`default`, `outline`, `muted`), `size` (`default`, `sm`), `title`, `description`, slots `<x-slot:media>`, `<x-slot:actions>` |

```blade
<x-basecoat::direction dir="rtl" lang="ar">
    <x-basecoat::item variant="outline" title="إشعار جديد" description="تم حفظ التغييرات." />
</x-basecoat::direction>
```
