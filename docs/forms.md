# Forms

Build accessible forms with Basecoat labels, text inputs, textareas, checkboxes, radios, switches, sliders, native selects, custom selects, comboboxes, OTP inputs, and field wrappers.

## Labels and native controls

| Component | Root element | Props |
| --- | --- | --- |
| `<x-basecoat::label>` | `<label class="label">` | `for_id` / `target` (or standard `for` attribute) |
| `<x-basecoat::input>` | `<input type="text" class="input">` | `invalid: bool` (`aria-invalid="true"`) |
| `<x-basecoat::textarea>` | `<textarea class="textarea">` | `invalid: bool`, `value: Option<String>` (escaped) |
| `<x-basecoat::native-select>` | `<select class="select">` | `invalid: bool` |
| `<x-basecoat::slider>` | `<input type="range" class="input">` | `invalid: bool` |

```blade
<x-basecoat::label for="company">Company name</x-basecoat::label>
<x-basecoat::input id="company" name="company" placeholder="Acme Corp" :invalid="has_error" />
<x-basecoat::textarea id="bio" name="bio" rows="4" :value="bio" />
<x-basecoat::native-select id="country" name="country">
    <option value="BE">Belgium</option>
    <option value="NL">Netherlands</option>
</x-basecoat::native-select>
<x-basecoat::slider name="volume" min="0" max="100" value="40" aria-label="Volume" />
```

## Checkboxes, radios, and switches

- `<x-basecoat::checkbox>`, `<x-basecoat::radio>`, and `<x-basecoat::switch>` accept `label: Option<String>`, `invalid: bool`, and a default slot.
- When `label` or the default slot is non-empty, the control wraps in `<label class="label gap-3">` so clicking the label toggles the control.
- `<x-basecoat::radio-group>` wraps radio options in `<fieldset role="radiogroup">` with optional `legend` / `label` and `orientation` (`vertical` or `horizontal`).

```blade
<x-basecoat::switch name="weekly_digest" :checked="digest" label="Send weekly summary email" />

<x-basecoat::radio-group legend="Billing cycle" orientation="vertical">
    <x-basecoat::radio name="cycle" value="monthly" label="Monthly" checked />
    <x-basecoat::radio name="cycle" value="annual" label="Annual" />
</x-basecoat::radio-group>
```

## Input groups and OTP inputs

- `<x-basecoat::input-group>` renders `<div class="input-group">` with optional `<x-slot:start>` (`data-align="inline-start"`) and `<x-slot:end>` (`data-align="inline-end"`).
- `<x-basecoat::input-otp>` requires an explicit valid `id` prop and accepts `length` (default `6`, max `16`), `name`, `separator_after` (for example `3`), and `invalid: bool`.

```blade
<x-basecoat::input-group>
    <x-slot:start><span>https://</span></x-slot:start>
    <x-basecoat::input name="domain" placeholder="example.com" />
</x-basecoat::input-group>

<x-basecoat::input-otp id="verify-code" name="code" :length="6" :separator-after="3" />
```

## Form field wrapper (`<x-basecoat::field>`)

Wraps a label, control slot, helper description, and error alert in Basecoat's `.field` layout.

- Props: `id`, `label`, `description`, `error`, `required: bool`, `invalid: bool`, `orientation` (`vertical`, `horizontal`, `responsive`).
- Slots: `<x-slot:label>`, default slot for the control, `<x-slot:description>`, `<x-slot:error>`.
- When `id` is set, description renders with `id="{id}-description"` and error renders with `id="{id}-error" role="alert"`. Pass a validation message or `Value::Null` for `email_error`. The template includes the error ID in `aria-describedby` only when there is an error.

```blade
<x-basecoat::field
    id="account-email"
    label="Email address"
    description="Invoices are sent here."
    :error="email_error"
    :invalid="email_error.is_some()"
    required
>
    <x-basecoat::input
        id="account-email"
        name="email"
        type="email"
        :invalid="email_error.is_some()"
        :aria-describedby="if email_error.is_some() { 'account-email-description account-email-error' } else { 'account-email-description' }"
        required
    />
</x-basecoat::field>
```

## Custom select (`<x-basecoat::select>`)

Matches Basecoat's `select` macro structure and JavaScript controller (`select.min.js`). Requires an explicit `id`.

- Props: `id` *(required)*, `name`, `selected`, `items`, `multiple: bool`, `placeholder`, `close_on_select: bool`, `format` (`value` or `object`), `main_attrs`, `trigger_attrs`, `popover_attrs`, `listbox_attrs`, `input_attrs`.
- Pass structured `:items` (escaped plain text; supports `item`, `group`, and `separator` entries) or compose options via `<x-basecoat::select.group>` and `<x-basecoat::select.option>`.

```blade
<x-basecoat::select id="stage-select" name="stage" placeholder="Select stage" selected="qualified">
    <x-basecoat::select.group id="pipeline-group" label="Pipeline">
        <x-basecoat::select.option value="new">New</x-basecoat::select.option>
        <x-basecoat::select.option value="qualified" :selected="true">Qualified</x-basecoat::select.option>
    </x-basecoat::select.group>
</x-basecoat::select>
```

## Combobox (`<x-basecoat::combobox>`)

Matches Basecoat's input-first `combobox` macro (`combobox.min.js`). Requires an explicit `id`.

- Props: `id` *(required)*, `name`, `selected`, `multiple: bool`, `placeholder`, `close_on_select: bool`, `clear: bool`, `auto_highlight: bool`, `format` (`value` or `object`), `main_attrs`, `input_attrs`, `popover_attrs`, `listbox_attrs`, `hidden_input_attrs`.

```blade
<x-basecoat::combobox id="tags-picker" name="tags" :multiple="true" :close-on-select="true" placeholder="Add tags">
    <div role="option" data-value="rust">Rust</div>
    <div role="option" data-value="blade">Blade</div>
</x-basecoat::combobox>
```
