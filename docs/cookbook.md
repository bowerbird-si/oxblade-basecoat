# Cookbook

Three tested screens built with `oxblade-basecoat`: a settings form with validation errors, a filterable data table, and a command palette.

Every template in this cookbook is compiled and asserted in [`crates/oxblade-basecoat/tests/cookbook.rs`](../crates/oxblade-basecoat/tests/cookbook.rs).

## Settings form with validation errors

**Goal:** Build a workspace settings form with accessible labels, helper text, server-side error alerts, a custom select, a switch, and a confirmation alert dialog.

**Setup:** Register `oxblade-basecoat` on your `oxblade` environment (or add `BasecoatServiceProvider` in Laravel) and pass `workspace`, `roles`, and `name_error` into the view. Pass a validation message or `Value::Null` for `name_error`. Use `name_error.is_some()` to check whether there is an error.

```blade
<form method="POST" action="/settings/workspace" class="space-y-6">
    <x-basecoat::card title="Workspace settings" description="Manage your display name, default role, and notifications.">
        @if(name_error.is_some())
            <x-basecoat::alert variant="destructive" class="alert-destructive" title="Fix the highlighted fields">
                Review the validation errors below before saving.
            </x-basecoat::alert>
        @endif

        <x-basecoat::field
            id="workspace-name"
            label="Workspace name"
            description="Shown in emails and billing receipts."
            :error="name_error"
            :invalid="name_error.is_some()"
            required
        >
            <x-basecoat::input
                id="workspace-name"
                name="name"
                :value="workspace.name"
                :invalid="name_error.is_some()"
                :aria-describedby="if name_error.is_some() { 'workspace-name-description workspace-name-error' } else { 'workspace-name-description' }"
                required
            />
        </x-basecoat::field>

        <x-basecoat::field id="default-role-trigger" label="Default member role">
            <x-basecoat::select
                id="default-role"
                name="default_role"
                :selected="workspace.default_role"
                :items="roles"
                placeholder="Choose a role"
            />
        </x-basecoat::field>

        <x-basecoat::switch
            name="weekly_digest"
            :checked="workspace.weekly_digest"
            label="Send weekly digest email"
        />

        <x-slot:footer>
            <x-basecoat::button type="submit">Save settings</x-basecoat::button>
            <x-basecoat::button type="button" variant="destructive" data-bc-dialog-open="delete-workspace">
                Delete workspace
            </x-basecoat::button>
        </x-slot:footer>
    </x-basecoat::card>
</form>

<x-basecoat::alert-dialog
    id="delete-workspace"
    title="Delete this workspace?"
    description="All records and invitations will be removed."
>
    <x-slot:footer>
        <x-basecoat::button variant="outline" data-bc-dialog-close="true">Cancel</x-basecoat::button>
        <x-basecoat::button variant="destructive">Confirm delete</x-basecoat::button>
    </x-slot:footer>
</x-basecoat::alert-dialog>
```

**How it works and pitfalls:**
- `<x-basecoat::field>` creates `id="workspace-name-description"` and `id="workspace-name-error"` (`role="alert"`). Keep `aria-describedby` and `:invalid` on `<x-basecoat::input>` so assistive technologies can associate the message with the input.
- `<x-basecoat::select>` requires an explicit `id` (`default-role`) and emits its trigger button with `id="default-role-trigger"`. Point `<x-basecoat::field>` at `default-role-trigger` so clicking the `<label>` focuses the operable button. Every label in `:items` is escaped.
- `<x-basecoat::button data-bc-dialog-open="delete-workspace">` opens `<x-basecoat::alert-dialog>` without inline `onclick`.

## Data table with filter sheet and column popover

**Goal:** Render a server-driven data table with a search input, a slide-over filter sheet, a column visibility popover, per-row action menus, and pagination — with zero LGPL client-side table libraries.

**Setup:** Pass `contacts` (each with a unique `id`, `name`, `email`, `status`, and `initials`), `page`, `last_page`, and `row_actions` to the template.

```blade
<x-basecoat::table caption="Contacts">
    <x-slot:toolbar>
        <div class="flex flex-wrap items-center justify-between gap-3">
            <x-basecoat::input-group>
                <x-basecoat::input name="q" placeholder="Search contacts..." aria-label="Search contacts" />
            </x-basecoat::input-group>

            <div class="flex items-center gap-2">
                <x-basecoat::sheet id="contacts-filters" trigger="Filters" title="Filter contacts" side="right">
                    <form id="contacts-filter-form" method="GET" action="/contacts">
                        <x-basecoat::field id="filter-status" label="Status">
                            <x-basecoat::native-select id="filter-status" name="status">
                                <option value="">All statuses</option>
                                <option value="active">Active</option>
                                <option value="archived">Archived</option>
                            </x-basecoat::native-select>
                        </x-basecoat::field>
                    </form>
                    <x-slot:footer>
                        <x-basecoat::button variant="outline" data-bc-dialog-close="true">Close</x-basecoat::button>
                        <x-basecoat::button type="submit" form="contacts-filter-form">Apply filters</x-basecoat::button>
                    </x-slot:footer>
                </x-basecoat::sheet>

                <x-basecoat::popover id="contacts-columns" trigger="Columns" side="bottom" align="end">
                    <div class="grid gap-2">
                        <x-basecoat::checkbox name="cols[]" value="email" label="Email" checked />
                        <x-basecoat::checkbox name="cols[]" value="status" label="Status" checked />
                    </div>
                </x-basecoat::popover>
            </div>
        </div>
    </x-slot:toolbar>

    <x-basecoat::table.head>
        <x-basecoat::table.row>
            <x-basecoat::table.th>Contact</x-basecoat::table.th>
            <x-basecoat::table.th>Email</x-basecoat::table.th>
            <x-basecoat::table.th>Status</x-basecoat::table.th>
            <x-basecoat::table.th class="text-right">Actions</x-basecoat::table.th>
        </x-basecoat::table.row>
    </x-basecoat::table.head>

    <x-basecoat::table.body>
        @foreach(contact in contacts)
            <x-basecoat::table.row>
                <x-basecoat::table.td>
                    <div class="flex items-center gap-2">
                        <x-basecoat::avatar :fallback="contact.initials" size="sm" />
                        <span>{{ contact.name }}</span>
                    </div>
                </x-basecoat::table.td>
                <x-basecoat::table.td>{{ contact.email }}</x-basecoat::table.td>
                <x-basecoat::table.td>
                    <x-basecoat::badge variant="outline">{{ contact.status }}</x-basecoat::badge>
                </x-basecoat::table.td>
                <x-basecoat::table.td class="text-right">
                    <x-basecoat::dropdown-menu
                        id="contact-actions-{{ contact.id }}"
                        trigger="Actions"
                        :items="row_actions"
                    />
                </x-basecoat::table.td>
            </x-basecoat::table.row>
        @endforeach
    </x-basecoat::table.body>

    <x-slot:pagination>
        <x-basecoat::pagination :current="page" :total="last_page" base-url="/contacts" />
    </x-slot:pagination>
</x-basecoat::table>
```

**How it works and pitfalls:**
- Every row dropdown uses a record-derived ID (`id="contact-actions-{{ contact.id }}"`) so sorting or partial HTML swaps never collide across rows.
- `<x-basecoat::sheet>` and `<x-basecoat::popover>` work with Basecoat's `drawer.min.js` and `popover.min.js` included in `@basecoatScripts`.
- If a row cell also uses Vue 3 bindings, remember Blade's `::class="..."` syntax forwards literal `:class="..."` while `@click` and `v-model` pass through directly.

## Command palette with shortcuts and toast feedback

**Goal:** Add a keyboard-searchable global command dialog opened by a header button (or `Cmd+K` in your app script) alongside a page-level toast container.

**Setup:** Include `@basecoatScripts` so Basecoat's `command.min.js`, `toast.min.js`, and `oxblade-basecoat.min.js` initialize automatically. Pass `commands` and `toasts` from your controller.

```blade
<header class="flex items-center justify-between gap-4">
    <x-basecoat::button variant="outline" data-bc-dialog-open="global-command">
        Search commands
        <x-basecoat::kbd>⌘K</x-basecoat::kbd>
    </x-basecoat::button>
    <x-basecoat::theme-switcher />
</header>

<x-basecoat::command-dialog
    id="global-command"
    placeholder="Jump to a page or run an action..."
    empty-text="No matching commands."
    :items="commands"
/>

<x-basecoat::toaster align="end" :toasts="toasts" />
```

Bind `Cmd+K` / `Ctrl+K` in your external application JavaScript bundle so the shortcut works without inline script handlers:

```javascript
document.addEventListener('keydown', (event) => {
  if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'k') {
    event.preventDefault();
    const dialog = document.getElementById('global-command');
    if (dialog instanceof HTMLDialogElement && !dialog.open) dialog.showModal();
  }
});
```

**How it works and pitfalls:**
- `<x-basecoat::command-dialog>` uses `data-bc-backdrop-close="true"` and `<x-basecoat::button data-bc-dialog-open="global-command">` so no inline `onclick` handler is required under strict CSP.
- Keep only one `<x-basecoat::toaster>` per page because Basecoat's runtime queries `#toaster`.
- All command labels, keywords, toast titles, and descriptions in `commands` and `toasts` are HTML-escaped on the server.

## Next steps

- [Getting started](getting-started.md) — install the crate and register `BasecoatServiceProvider`.
- [Migrating from Basecoat](migrating-from-basecoat.md) — translate Basecoat HTML and Nunjucks macros to Blade.
- [Assets and theming](assets-and-theming.md) — configure SRI, CSP nonces, Tailwind CSS v4, and dark mode.
- [Troubleshooting](troubleshooting.md) — `Error` reference table and common frontend traps.
