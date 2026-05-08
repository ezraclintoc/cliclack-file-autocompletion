use cliclack_file_autocompletion::{FileAutocompleteExt, FileSettings, FileSuggest};

fn main() -> std::io::Result<()> {
    cliclack::intro("File Autocomplete Demo")?;

    let _simple: String = cliclack::input("Pick any file (simple)")
        .file_autocomplete()
        .interact()?;

    let _with_folders: String = cliclack::input("Pick a file or folder")
        .file_autocomplete_with(FileSettings {
            allow_folders: true,
            show_hidden: true,
            ..Default::default()
        })
        .interact()?;

    let _rs_only: String = cliclack::input("Pick a .rs file")
        .autocomplete(FileSuggest::new(".").with_settings(FileSettings {
            extensions: Some(vec!["rs".into()]),
            ..Default::default()
        }))
        .interact()?;

    cliclack::outro("Done!")?;
    Ok(())
}
