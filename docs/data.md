# Data and media

Display structured records, user avatars, keyboard shortcuts, carousels, code snippets, chart canvases, and activity streams using Basecoat's semantic markup.

## Table (`<x-basecoat::table>`)

Renders Basecoat's `.table-container` and `<table class="table">` without bundling LGPL client-side table libraries (`simple-datatables` is intentionally excluded). Compose server-driven data tables using `<x-slot:toolbar>`, `<x-slot:pagination>`, and the table sub-components:

- `<x-basecoat::table>`: optional `caption` prop, `<x-slot:toolbar>`, `<x-slot:head>`, default slot, `<x-slot:foot>`, `<x-slot:pagination>`.
- Sub-components: `<x-basecoat::table.head>`, `<x-basecoat::table.body>`, `<x-basecoat::table.foot>`, `<x-basecoat::table.row>`, `<x-basecoat::table.th>` (`scope` defaults to `"col"`), `<x-basecoat::table.td>`.

```blade
<x-basecoat::table caption="Recent invoices">
    <x-basecoat::table.head>
        <x-basecoat::table.row>
            <x-basecoat::table.th>Invoice</x-basecoat::table.th>
            <x-basecoat::table.th>Status</x-basecoat::table.th>
            <x-basecoat::table.th class="text-right">Amount</x-basecoat::table.th>
        </x-basecoat::table.row>
    </x-basecoat::table.head>
    <x-basecoat::table.body>
        <x-basecoat::table.row>
            <x-basecoat::table.td>INV-1042</x-basecoat::table.td>
            <x-basecoat::table.td><x-basecoat::badge>Paid</x-basecoat::badge></x-basecoat::table.td>
            <x-basecoat::table.td class="text-right">$240.00</x-basecoat::table.td>
        </x-basecoat::table.row>
    </x-basecoat::table.body>
</x-basecoat::table>
```

See [Recipe 2 in the Cookbook](cookbook.md#data-table-with-filter-sheet-and-column-popover) for a full data table with search, filters, row actions, and pagination.

## Avatar and avatar group (`<x-basecoat::avatar>`, `<x-basecoat::avatar-group>`)

- `<x-basecoat::avatar>`: renders `<span class="avatar">` with optional `size` (`sm`, `lg`), `src` (validated URL), `alt`, `fallback` initials, and `<x-slot:badge>`.
- `<x-basecoat::avatar-group>`: renders `<div class="avatar-group">`.

```blade
<x-basecoat::avatar-group>
    <x-basecoat::avatar src="/avatars/jane.png" alt="Jane Van Placeholder" fallback="JP" />
    <x-basecoat::avatar fallback="AL" size="sm" />
</x-basecoat::avatar-group>
```

## Kbd, carousel, code block, and chart

| Component | Purpose | Key props / notes |
| --- | --- | --- |
| `<x-basecoat::kbd>` | Keyboard shortcut pill (`<kbd class="kbd">`) | Default slot (`⌘K`) |
| `<x-basecoat::carousel>` | Horizontal snap track (`.carousel`) | `label`, `controls: bool` (adds prev/next buttons for `carousel.min.js`) |
| `<x-basecoat::code-block>` | Syntax/copy container (`.code-block`) | `filename` / `title`, `language`, `copy: Option<bool>` (default `true`), `code` (escaped) or default slot |
| `<x-basecoat::chart>` | Chart canvas (`<canvas role="img">`) | `id`, `label`; load Chart.js separately and pass `:chart="true"` to `<x-basecoat::scripts />` |

```blade
<x-basecoat::code-block filename="Cargo.toml" language="toml" :code="snippet" />
<x-basecoat::chart id="revenue-chart" label="Monthly revenue" height="240" />
```

## Messaging and activity primitives

Basecoat v1.3.0 includes four semantic primitives for chat panels, attachments, and build or audit timelines:

- `<x-basecoat::attachment>`: file card (`.attachment`) with optional `href` (validated), `name`, `meta` / `size`, `<x-slot:icon>`, and `<x-slot:actions>`.
- `<x-basecoat::bubble>`: chat bubble (`.bubble`) with optional `align` (`start`, `end`) and `variant`.
- `<x-basecoat::message>`: message list/item wrapper matching Basecoat's `.message` rules (`align`).
- `<x-basecoat::trace>`: ordered activity timeline (`<ol class="trace" role="list">`, optional `label`).
