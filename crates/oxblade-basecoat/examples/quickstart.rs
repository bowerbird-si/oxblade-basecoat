//! Render a Basecoat card and dialog with standalone oxblade.

use oxblade::{engine::Environment, loader::MemoryLoader};

fn main() -> oxblade::error::Result<()> {
    let blade = oxblade_basecoat::register(Environment::builder(MemoryLoader::new()))?.build();
    let html = blade.render_str(
        r#"
@basecoatStyles
<x-basecoat::card>
    <x-basecoat::card.header title="Project status" />
    <x-basecoat::card.content>
        <x-basecoat::badge>Ready</x-basecoat::badge>
        <x-basecoat::button data-bc-dialog-open="details">View details</x-basecoat::button>
    </x-basecoat::card.content>
</x-basecoat::card>
<x-basecoat::dialog id="details" title="Project details">
    <p>The project is ready for review.</p>
    <x-slot:footer>
        <x-basecoat::button data-bc-dialog-close="true">Close</x-basecoat::button>
    </x-slot:footer>
</x-basecoat::dialog>
@basecoatScripts
"#,
        Default::default(),
    )?;
    println!("{html}");
    Ok(())
}
